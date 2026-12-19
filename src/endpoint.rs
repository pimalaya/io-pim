//! # Endpoint
//!
//! A binding's configuration with what the caller keeps beside it
//! ([`PimEndpoint`]): the session, opened on the first call and kept
//! across the next ones, and the secret, resolved once
//! ([`PimSecret`], [`pim_secret_get`]) and forgotten when the server
//! refuses it. An endpoint runs each capability through a trait of its
//! own taking `&mut self` (such as [`PimEndpointEnvelopeList`]), in two
//! variants like the capabilities, which an enum of endpoints delegates
//! ([`pim_backend!`](crate::pim_backend)).

use alloc::{
    string::{String, ToString},
    vec,
};
use core::mem;

use io_free::{io::Io, vocab::Yields};
use io_process::{ProcessAsk, ProcessCommand, ProcessExec};
use secrecy::SecretString;

use crate::{
    capability::{PimCapabilities, PimCapability, PimSupport},
    error::{PimError, PimErrorCode, Result},
    mail::{
        envelope::{PimEnvelopeList, PimEnvelopeListLocal},
        flag::{PimFlagWrite, PimFlagWriteLocal},
        mailbox::{
            PimMailboxCreate, PimMailboxCreateLocal, PimMailboxDelete, PimMailboxDeleteLocal,
            PimMailboxList, PimMailboxListLocal, PimMailboxRename, PimMailboxRenameLocal,
        },
        message::{
            PimMessageAdd, PimMessageAddLocal, PimMessageCopy, PimMessageCopyLocal,
            PimMessageDelete, PimMessageDeleteLocal, PimMessageGet, PimMessageGetLocal,
            PimMessageMove, PimMessageMoveLocal, PimMessageTrash, PimSubmit, PimSubmitLocal,
        },
        search::{PimEnvelopeSearch, PimEnvelopeSearchLocal},
        vacation::{PimVacationGet, PimVacationGetLocal, PimVacationSet, PimVacationSetLocal},
    },
    session::{PimBackend, PimSession, PimSessionOpen, PimSessionOpenLocal},
};

/// Where the password or token of a session comes from.
#[derive(Clone, Debug)]
pub enum PimSecret {
    /// Given in clear.
    Raw(SecretString),
    /// Printed by a shell command, its trailing line break dropped.
    Command(String),
}

/// Resolves `secret`, running its command through the host; a command
/// failing or printing invalid UTF-8 fails coded
/// [`Secret`](PimErrorCode::Secret).
pub async fn pim_secret_get<V: Yields<ProcessExec>>(
    io: Io<V>,
    secret: &PimSecret,
) -> Result<SecretString> {
    let command = match secret {
        PimSecret::Raw(secret) => return Ok(secret.clone()),
        PimSecret::Command(command) => command,
    };

    let command = ProcessCommand {
        argv: vec!["sh".to_string(), "-c".to_string(), command.clone()],
        stdin: vec![],
    };

    let output = io.exec(command).await;

    if output.status != Some(0) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let text = alloc::format!("secret command failed: {}", stderr.trim());
        return Err(PimError::new(PimErrorCode::Secret, text));
    }

    let Ok(stdout) = String::from_utf8(output.stdout) else {
        let text = "secret command printed invalid UTF-8";
        return Err(PimError::new(PimErrorCode::Secret, text));
    };

    let secret = stdout.trim_end_matches(['\r', '\n']);
    Ok(SecretString::from(secret))
}

/// A binding's configuration, its secret, and the session and password
/// kept between calls.
///
/// A call opens the session when none is kept, the secret resolved once
/// and kept unless the server refused it. The session is kept after a
/// call unless the call failed, the session is lost or the binding keeps
/// none ([`PimBackend::KEEP`]): it is then closed. A session is marked in
/// use during a call, so a call dropped half-way (an interrupted command,
/// a cancelled task) leaves it marked, and the next call closes it before
/// opening another.
pub struct PimEndpoint<C: PimBackend> {
    /// The binding's configuration.
    pub config: C,
    /// Where the password or token comes from, `None` for a binding
    /// needing none.
    pub secret: Option<PimSecret>,
    session: Option<C::Session>,
    in_use: bool,
    password: Option<SecretString>,
}

impl<C: PimBackend> PimEndpoint<C> {
    /// An endpoint keeping no session yet.
    pub fn new(config: C, secret: Option<PimSecret>) -> Self {
        Self {
            config,
            secret,
            session: None,
            in_use: false,
            password: None,
        }
    }

    /// Whether a session is kept.
    pub fn is_open(&self) -> bool {
        self.session.is_some()
    }

    /// The session kept, if any.
    pub fn session(&self) -> Option<&C::Session> {
        self.session.as_ref()
    }

    /// Forgets the password resolved, the next session resolving the
    /// secret again.
    pub fn forget_secret(&mut self) {
        self.password = None;
    }
}

/// The error of a session gone between its opening and its use, which
/// only a broken invariant gives.
fn session_gone() -> PimError {
    PimError::new(PimErrorCode::Session, "session gone")
}

macro_rules! endpoint_session {
    ($open:ident, $ready:ident, $settle:ident, $session_open:ident, $drop:ident) => {
        impl<C: PimBackend> PimEndpoint<C> {
            async fn $ready<V>(&mut self, io: Io<V>) -> Result<()>
            where
                V: Yields<ProcessExec>,
                C: $open<V>,
            {
                if mem::take(&mut self.in_use) {
                    self.$drop(io).await;
                }

                if self.session.is_none() {
                    let session = self.$session_open(io).await?;
                    self.session = Some(session);
                }

                self.in_use = true;
                Ok(())
            }

            async fn $settle<V>(&mut self, io: Io<V>, ok: bool)
            where
                C: $open<V>,
            {
                self.in_use = false;
                let lost = self.session.as_ref().is_some_and(PimSession::is_lost);
                if !ok || lost || !C::KEEP {
                    self.$drop(io).await;
                }
            }

            async fn $session_open<V>(&mut self, io: Io<V>) -> Result<C::Session>
            where
                V: Yields<ProcessExec>,
                C: $open<V>,
            {
                let password = match (self.password.take(), &self.secret) {
                    (Some(password), _) => Some(password),
                    (None, None) => None,
                    (None, Some(secret)) => Some(pim_secret_get(io, secret).await?),
                };

                let session = <C as $open<V>>::session_open(&self.config, io, password.clone());
                let session = session.await;

                let refused = matches!(&session, Err(err) if matches!(err.code, PimErrorCode::Secret));
                if !refused {
                    self.password = password;
                }

                session
            }

            async fn $drop<V>(&mut self, io: Io<V>)
            where
                C: $open<V>,
            {
                if let Some(session) = self.session.take() {
                    let _ = <C as $open<V>>::session_close(&self.config, io, session).await;
                }
            }
        }
    };
}

endpoint_session!(PimSessionOpen, ready, settle, session_open, drop_session);
endpoint_session!(
    PimSessionOpenLocal,
    ready_local,
    settle_local,
    session_open_local,
    drop_session_local
);

/// What an endpoint, or an enum of them, serves.
pub trait PimSupports {
    /// Whether `capability` is served, maybe in part.
    fn supports(&self, capability: PimCapability) -> bool;
}

impl<C: PimBackend + PimCapabilities> PimSupports for PimEndpoint<C> {
    fn supports(&self, capability: PimCapability) -> bool {
        let support = self.config.support(capability);
        support.is_some_and(PimSupport::is_served)
    }
}

/// The closing and keeping alive of an endpoint's session.
///
/// Its futures are `Send`; [`PimEndpointSessionLocal`] is the variant for
/// an endpoint whose are not.
pub trait PimEndpointSession<V>: Send {
    /// Closes the session kept, if any.
    fn close(&mut self, io: Io<V>) -> impl Future<Output = Result<()>> + Send;

    /// Keeps the session kept alive, closing it when that fails.
    fn keep(&mut self, io: Io<V>) -> impl Future<Output = Result<()>> + Send;
}

/// [`PimEndpointSession`] for an endpoint whose futures are not `Send`.
#[allow(async_fn_in_trait)]
pub trait PimEndpointSessionLocal<V> {
    /// Closes the session kept, if any.
    async fn close(&mut self, io: Io<V>) -> Result<()>;

    /// Keeps the session kept alive, closing it when that fails.
    async fn keep(&mut self, io: Io<V>) -> Result<()>;
}

macro_rules! endpoint_session_impl {
    ($trait:ident, $open:ident, $drop:ident, $($send:tt)*) => {
        impl<V, C: $open<V>> $trait<V> for PimEndpoint<C> {
            fn close(&mut self, io: Io<V>) -> impl Future<Output = Result<()>> $($send)* {
                async move {
                    self.in_use = false;
                    match self.session.take() {
                        Some(session) => <C as $open<V>>::session_close(&self.config, io, session).await,
                        None => Ok(()),
                    }
                }
            }

            fn keep(&mut self, io: Io<V>) -> impl Future<Output = Result<()>> $($send)* {
                async move {
                    if mem::take(&mut self.in_use) {
                        self.$drop(io).await;
                    }

                    let Some(session) = &mut self.session else {
                        return Ok(());
                    };

                    let kept = <C as $open<V>>::session_keep(&self.config, io, session).await;
                    if kept.is_err() {
                        self.$drop(io).await;
                    }

                    kept
                }
            }
        }
    };
}

endpoint_session_impl!(PimEndpointSession, PimSessionOpen, drop_session, + Send);
endpoint_session_impl!(
    PimEndpointSessionLocal,
    PimSessionOpenLocal,
    drop_session_local,
);

/// Declares, for each capability of the list, the endpoint trait in its
/// two variants and their impls on [`PimEndpoint`].
#[doc(hidden)]
#[macro_export]
macro_rules! __pim_endpoint_traits {
    (
        {}
        $([
            $ep:ident $epl:ident $cap:ident $capl:ident $method:ident
            [$($route:ident)+] ($params:ty) ($out:ty)
        ])*
    ) => {
        $(
            #[doc = concat!(
                "[`", stringify!($cap), "`] on an endpoint, the session and ",
                "secret kept; its futures are `Send`, [`", stringify!($epl),
                "`] being the variant for an endpoint whose are not."
            )]
            pub trait $ep<V>: Send {
                #[doc = concat!("Runs [`", stringify!($cap), "`].")]
                fn $method(
                    &mut self,
                    io: Io<V>,
                    params: &$params,
                ) -> impl Future<Output = Result<$out>> + Send;
            }

            #[doc = concat!(
                "[`", stringify!($ep), "`] for an endpoint whose futures are ",
                "not `Send`."
            )]
            #[allow(async_fn_in_trait)]
            pub trait $epl<V> {
                #[doc = concat!("Runs [`", stringify!($capl), "`].")]
                async fn $method(&mut self, io: Io<V>, params: &$params) -> Result<$out>;
            }

            impl<V, C> $ep<V> for PimEndpoint<C>
            where
                V: Yields<ProcessExec>,
                C: PimSessionOpen<V> + $cap<V>,
            {
                fn $method(
                    &mut self,
                    io: Io<V>,
                    params: &$params,
                ) -> impl Future<Output = Result<$out>> + Send {
                    async move {
                        self.ready(io).await?;
                        let output = match &mut self.session {
                            Some(session) => {
                                <C as $cap<V>>::$method(&self.config, io, session, params).await
                            }
                            None => Err(session_gone()),
                        };
                        self.settle(io, output.is_ok()).await;
                        output
                    }
                }
            }

            impl<V, C> $epl<V> for PimEndpoint<C>
            where
                V: Yields<ProcessExec>,
                C: PimSessionOpenLocal<V> + $capl<V>,
            {
                async fn $method(&mut self, io: Io<V>, params: &$params) -> Result<$out> {
                    self.ready_local(io).await?;
                    let output = match &mut self.session {
                        Some(session) => {
                            <C as $capl<V>>::$method(&self.config, io, session, params).await
                        }
                        None => Err(session_gone()),
                    };
                    self.settle_local(io, output.is_ok()).await;
                    output
                }
            }
        )*
    };
}

crate::__pim_capabilities!(__pim_endpoint_traits {});

/// A backend serving nothing: the configuration of an endpoint whose
/// binding is compiled out, so an enum of endpoints keeps one type per
/// variant whatever the features (see
/// [`pim_backend!`](crate::pim_backend)).
#[derive(Clone, Copy, Debug, Default)]
pub struct PimNone;

impl PimBackend for PimNone {
    type Session = ();
}

impl PimCapabilities for PimNone {
    const CAPABILITIES: &'static [(PimCapability, PimSupport)] = &[];
}

impl<V> PimSessionOpen<V> for PimNone {
    async fn session_open(&self, _io: Io<V>, _secret: Option<SecretString>) -> Result<()> {
        Ok(())
    }

    async fn session_close(&self, _io: Io<V>, _session: ()) -> Result<()> {
        Ok(())
    }
}

impl<V> PimMailboxList<V> for PimNone {}
impl<V> PimMailboxCreate<V> for PimNone {}
impl<V> PimMailboxRename<V> for PimNone {}
impl<V> PimMailboxDelete<V> for PimNone {}
impl<V> PimEnvelopeList<V> for PimNone {}
impl<V> PimEnvelopeSearch<V> for PimNone {}
impl<V> PimMessageGet<V> for PimNone {}
impl<V> PimSubmit<V> for PimNone {}
impl<V> PimMessageAdd<V> for PimNone {}
impl<V> PimMessageCopy<V> for PimNone {}
impl<V> PimMessageMove<V> for PimNone {}
impl<V> PimMessageTrash<V> for PimNone {}
impl<V> PimFlagWrite<V> for PimNone {}
impl<V> PimVacationGet<V> for PimNone {}
impl<V> PimVacationSet<V> for PimNone {}

#[cfg(test)]
mod tests {
    use core::{
        pin::pin,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use alloc::{string::String, vec, vec::Vec};

    use io_free::{
        buffer::ReadBufferNone,
        io::Io,
        pump::{Pump, PumpState},
        vocab,
        vocab::Yields,
    };
    use io_process::{ProcessAsk, ProcessCommand, ProcessExec, ProcessOutput};
    use secrecy::{ExposeSecret, SecretString};

    use crate::{
        capability::{PimCapabilities, PimCapability, PimSupport},
        endpoint::{
            PimEndpoint, PimEndpointEnvelopeList, PimEndpointSession, PimSecret, PimSupports,
        },
        error::{PimError, PimErrorCode, Result},
        mail::envelope::{PimEnvelopeList, PimEnvelopeListParams, PimEnvelopes},
        session::{PimBackend, PimSession, PimSessionOpen},
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Exec(ProcessExec),
        }
    }

    const IO: Io<Hand> = Io::new();

    /// A backend counting its opens and closes, accepting the password
    /// `good` only, its calls failing or asking the host as told.
    #[derive(Default)]
    struct Fake<const KEEP: bool> {
        opened: AtomicUsize,
        closed: AtomicUsize,
        fail: bool,
        ask: bool,
    }

    struct FakeSession;

    impl PimSession for FakeSession {}

    impl<const KEEP: bool> PimBackend for Fake<KEEP> {
        type Session = FakeSession;
        const KEEP: bool = KEEP;
    }

    impl<const KEEP: bool> PimCapabilities for Fake<KEEP> {
        const CAPABILITIES: &'static [(PimCapability, PimSupport)] =
            &[(PimCapability::EnvelopeList, PimSupport::Full)];
    }

    impl<V: Yields<ProcessExec>, const KEEP: bool> PimSessionOpen<V> for Fake<KEEP> {
        async fn session_open(
            &self,
            _io: Io<V>,
            secret: Option<SecretString>,
        ) -> Result<FakeSession> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            match secret {
                Some(secret) if secret.expose_secret() == "good" => Ok(FakeSession),
                _ => Err(PimError::new(PimErrorCode::Secret, "refused")),
            }
        }

        async fn session_close(&self, _io: Io<V>, _session: FakeSession) -> Result<()> {
            self.closed.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    impl<V: Yields<ProcessExec>, const KEEP: bool> PimEnvelopeList<V> for Fake<KEEP> {
        async fn envelope_list(
            &self,
            io: Io<V>,
            _session: &mut FakeSession,
            _params: &PimEnvelopeListParams<'_>,
        ) -> Result<PimEnvelopes> {
            if self.ask {
                let argv = vec![String::from("true")];
                io.exec(ProcessCommand {
                    argv,
                    stdin: vec![],
                })
                .await;
            }

            match self.fail {
                true => Err(PimError::new(PimErrorCode::Backend, "failed")),
                false => Ok(PimEnvelopes::default()),
            }
        }
    }

    const PARAMS: PimEnvelopeListParams<'static> = PimEnvelopeListParams {
        mailbox: "INBOX",
        page: 1,
        size: None,
        attachment: false,
    };

    /// Runs `endpoint`'s envelope list, answering each command with
    /// `stdout`, `stop` requests at most; the output, `None` when stopped,
    /// and the commands run.
    fn list<const KEEP: bool>(
        endpoint: &mut PimEndpoint<Fake<KEEP>>,
        stdout: &str,
        stop: usize,
    ) -> (Option<Result<PimEnvelopes>>, usize) {
        let call = PimEndpointEnvelopeList::envelope_list(endpoint, IO, &PARAMS);
        let call = pin!(call);
        let mut buffer = ReadBufferNone::default();
        let mut pump = Pump::<Hand, _, _>::new(call, &mut buffer);
        let mut commands = 0;

        loop {
            match pump.resume() {
                PumpState::Yielded { .. } if commands == stop => break (None, commands),
                PumpState::Yielded { answer, .. } => {
                    commands += 1;
                    let stdout = Vec::from(stdout.as_bytes());
                    let output = ProcessOutput {
                        status: Some(0),
                        stdout,
                        stderr: vec![],
                    };
                    answer.reply(<Hand as Yields<ProcessExec>>::reply(output));
                }
                PumpState::Complete(output) => break (Some(output), commands),
            }
        }
    }

    fn endpoint<const KEEP: bool>(fake: Fake<KEEP>) -> PimEndpoint<Fake<KEEP>> {
        let secret = PimSecret::Command(String::from("pass show test"));
        PimEndpoint::new(fake, Some(secret))
    }

    fn counts<const KEEP: bool>(endpoint: &PimEndpoint<Fake<KEEP>>) -> (usize, usize) {
        let opened = endpoint.config.opened.load(Ordering::Relaxed);
        let closed = endpoint.config.closed.load(Ordering::Relaxed);
        (opened, closed)
    }

    #[test]
    fn two_calls_run_on_one_session_the_secret_resolved_once() {
        let mut endpoint = endpoint(Fake::<true>::default());
        let (listed, commands) = list(&mut endpoint, "good\n", usize::MAX);
        assert!(listed.unwrap().is_ok());
        assert_eq!(1, commands);
        let (listed, commands) = list(&mut endpoint, "good\n", usize::MAX);
        assert!(listed.unwrap().is_ok());
        assert_eq!(0, commands);
        assert_eq!((1, 0), counts(&endpoint));
    }

    #[test]
    fn a_refused_secret_is_resolved_again_at_the_next_call() {
        let mut endpoint = endpoint(Fake::<true>::default());
        let (listed, commands) = list(&mut endpoint, "bad", usize::MAX);
        let refused = listed.unwrap();
        assert!(matches!(refused, Err(err) if matches!(err.code, PimErrorCode::Secret)));
        assert_eq!(1, commands);
        let (listed, commands) = list(&mut endpoint, "good", usize::MAX);
        assert!(listed.unwrap().is_ok());
        assert_eq!(1, commands);
    }

    #[test]
    fn a_failed_call_closes_its_session_and_keeps_the_secret() {
        let fake = Fake::<true> {
            fail: true,
            ..Fake::default()
        };
        let mut endpoint = endpoint(fake);
        let (listed, _) = list(&mut endpoint, "good", usize::MAX);
        assert!(listed.unwrap().is_err());
        assert!(!endpoint.is_open());
        let (_, commands) = list(&mut endpoint, "good", usize::MAX);
        assert_eq!(0, commands);
        assert_eq!((2, 2), counts(&endpoint));
    }

    #[test]
    fn a_binding_keeping_no_session_closes_it_after_each_call() {
        let mut endpoint = endpoint(Fake::<false>::default());
        list(&mut endpoint, "good", usize::MAX);
        list(&mut endpoint, "good", usize::MAX);
        assert!(!endpoint.is_open());
        assert_eq!((2, 2), counts(&endpoint));
    }

    #[test]
    fn a_call_dropped_half_way_closes_its_session_at_the_next() {
        let fake = Fake::<true> {
            ask: true,
            ..Fake::default()
        };
        let mut endpoint = endpoint(fake);
        let (listed, _) = list(&mut endpoint, "good", 1);
        assert!(listed.is_none());
        assert!(endpoint.is_open());
        let (listed, _) = list(&mut endpoint, "good", usize::MAX);
        assert!(listed.unwrap().is_ok());
        assert_eq!((2, 1), counts(&endpoint));
    }

    #[test]
    fn closing_an_endpoint_closes_its_session_once() {
        let mut endpoint = endpoint(Fake::<true>::default());
        list(&mut endpoint, "good", usize::MAX);
        {
            let closing = pin!(PimEndpointSession::close(&mut endpoint, IO));
            let mut buffer = ReadBufferNone::default();
            let mut pump = Pump::<Hand, _, _>::new(closing, &mut buffer);
            assert!(matches!(pump.resume(), PumpState::Complete(Ok(()))));
        }
        assert!(!endpoint.is_open());
        assert_eq!((1, 1), counts(&endpoint));
    }

    #[test]
    fn filing_a_copy_is_served_where_adding_is() {
        let endpoint = endpoint(Fake::<true>::default());
        assert!(endpoint.supports(PimCapability::EnvelopeList));
        assert!(!endpoint.supports(PimCapability::MessageFile));
    }
}
