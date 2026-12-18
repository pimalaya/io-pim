//! # Session
//!
//! What a binding is ([`PimBackend`]): its configuration, implementing
//! the capabilities, and the session it runs them on, which it opens,
//! keeps alive and closes ([`PimSessionOpen`]) but never holds. The
//! caller lends the session to each capability and keeps it in between;
//! the session tells whether a failure lost it and which streams it holds
//! ([`PimSession`]), so a caller may close one a dropped run never gave
//! back.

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
#[allow(async_fn_in_trait)]
pub trait PimSessionOpen<V>: PimBackend {
    /// Opens a session with the password or token `secret`, in clear; a
    /// server refusing it fails coded
    /// [`Secret`](crate::error::PimErrorCode::Secret), the stream closed.
    async fn session_open(&self, io: Io<V>, secret: Option<SecretString>) -> Result<Self::Session>;

    /// Keeps the session alive for an idle caller, nothing by default.
    async fn session_keep(&self, _io: Io<V>, _session: &mut Self::Session) -> Result<()> {
        Ok(())
    }

    /// Closes the session, politely when it is not lost (IMAP `LOGOUT`,
    /// SMTP `QUIT`), its streams in any case; a failure is the caller's to
    /// log, the streams being closed anyway.
    async fn session_close(&self, io: Io<V>, session: Self::Session) -> Result<()>;
}
