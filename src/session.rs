//! # Session
//!
//! What a binding is ([`PimBackend`]): its configuration, implementing
//! the capabilities, and the session it runs them on, which it opens,
//! keeps alive and closes ([`PimSessionOpen`]) but never holds. The
//! caller lends the session to each capability and keeps it in between
//! ([`PimEndpoint`](crate::endpoint::PimEndpoint) does); the session tells
//! whether a failure lost it and which streams it holds ([`PimSession`]).

use alloc::vec::Vec;

use io_free::{buffer::Handle, io::Io};
use secrecy::SecretString;

use crate::error::Result;

/// A binding: the configuration implementing the capabilities, run on a
/// session of its own type the caller lends.
pub trait PimBackend {
    /// The session the capabilities run on, `()` for a backend keeping
    /// none.
    type Session: PimSession;

    /// Whether a session outlives the call it was opened for: false for a
    /// session a server drops when idle (SMTP), closed after each call.
    const KEEP: bool = true;
}

/// What a caller keeping a session asks of it.
pub trait PimSession {
    /// Whether a failure left it out of step, every later command being
    /// refused: the caller closes it and opens another.
    fn is_lost(&self) -> bool {
        false
    }

    /// The streams it holds, which closing it closes.
    fn handles(&self) -> Vec<Handle> {
        Vec::new()
    }
}

/// No session: every call stands alone.
impl PimSession for () {}

/// The opening, keeping alive and closing of a binding's session.
///
/// Its futures are `Send`; [`PimSessionOpenLocal`] is the variant for a
/// backend whose are not, which every implementer of this one gets.
pub trait PimSessionOpen<V>: PimBackend<Session: Send> + Send + Sync {
    /// Opens a session with the password or token `secret`, in clear; a
    /// server refusing it fails coded
    /// [`Secret`](crate::error::PimErrorCode::Secret), the stream closed.
    fn session_open(
        &self,
        io: Io<V>,
        secret: Option<SecretString>,
    ) -> impl Future<Output = Result<Self::Session>> + Send;

    /// Keeps the session alive for an idle caller, nothing by default.
    fn session_keep(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
    ) -> impl Future<Output = Result<()>> + Send {
        async { Ok(()) }
    }

    /// Closes the session, politely when it is not lost (IMAP `LOGOUT`,
    /// SMTP `QUIT`), its streams in any case; a failure is the caller's to
    /// log, the streams being closed anyway.
    fn session_close(
        &self,
        io: Io<V>,
        session: Self::Session,
    ) -> impl Future<Output = Result<()>> + Send;
}

/// [`PimSessionOpen`] for a backend whose futures are not `Send`, run by
/// blocking hosts only.
#[allow(async_fn_in_trait)]
pub trait PimSessionOpenLocal<V>: PimBackend {
    /// Opens a session, as [`PimSessionOpen::session_open`] does.
    async fn session_open(&self, io: Io<V>, secret: Option<SecretString>) -> Result<Self::Session>;

    /// Keeps the session alive, nothing by default.
    async fn session_keep(&self, _io: Io<V>, _session: &mut Self::Session) -> Result<()> {
        Ok(())
    }

    /// Closes the session, as [`PimSessionOpen::session_close`] does.
    async fn session_close(&self, io: Io<V>, session: Self::Session) -> Result<()>;
}

impl<V, T: PimSessionOpen<V>> PimSessionOpenLocal<V> for T {
    async fn session_open(&self, io: Io<V>, secret: Option<SecretString>) -> Result<Self::Session> {
        PimSessionOpen::session_open(self, io, secret).await
    }

    async fn session_keep(&self, io: Io<V>, session: &mut Self::Session) -> Result<()> {
        PimSessionOpen::session_keep(self, io, session).await
    }

    async fn session_close(&self, io: Io<V>, session: Self::Session) -> Result<()> {
        PimSessionOpen::session_close(self, io, session).await
    }
}
