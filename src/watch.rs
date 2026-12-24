//! # Watch
//!
//! Following collections for as long as the host lets it. A binding
//! watches on the session the caller lends ([`PimWatch`]), handing each
//! batch of changes over as a [`PimEvent`] it emits, and moving the cursor
//! the caller lends once it did. [`pim_watch`] runs it on an endpoint
//! ([`PimEndpointWatch`]): it opens the session, watches, and after a
//! failure waits a doubling delay before trying again, each step told as a
//! [`PimEvent`]. A session the binding asks to renew ([`PimWatchEnd`]) is
//! opened again at once, silently.
//!
//! The watch owns no stop flag: the host ends it by interrupting the wait
//! of the binding or the sleep between two tries, and it returns `Ok`.

use core::{future::Future, time::Duration};

use alloc::{string::String, vec::Vec};

use io_free::{
    io::Io,
    vocab::{Emits, Yields},
};
use io_process::ProcessExec;
use io_time::{TimeAsk, TimeIo};

use crate::{
    capability::PimDomain,
    endpoint::{
        PimEndpointSession, PimEndpointSessionLocal, PimEndpointWatch, PimEndpointWatchLocal,
        PimMemo,
    },
    error::{PimError, PimErrorCode, Result},
    mail::flag::PimFlag,
    session::PimBackend,
};

/// The delay before the first try again, and after a healthy session.
pub const PIM_WATCH_FLOOR: Duration = Duration::from_secs(2);

/// The longest delay between two tries.
pub const PIM_WATCH_CEILING: Duration = Duration::from_secs(300);

/// How long a session lives to reset the delay to its floor.
pub const PIM_WATCH_HEALTHY: Duration = Duration::from_secs(60);

/// What a watch emits.
#[derive(Debug)]
pub enum PimEvent {
    /// What changed in a watched collection since its last batch.
    Changes(PimChanges),
    /// How the watch's session fares.
    Session(PimWatchSession),
}

/// A batch of changes of one watched collection.
#[derive(Clone, Debug)]
pub struct PimChanges {
    /// The domain of the collection.
    pub domain: PimDomain,
    /// The collection, as [`PimWatchCollection::name`] names it.
    pub collection: String,
    /// The changes, in order.
    pub changes: Vec<PimChange>,
}

/// One change in a watched collection, keyed by the backend's id.
#[derive(Clone, Debug)]
pub enum PimChange {
    /// An item arrived, its contents left to the caller to read.
    Added(String),
    /// An item left the collection, deleted or moved away.
    Removed(String),
    /// An item's contents changed where it stands.
    Edited(String),
    /// Flags were set on an item.
    FlagsAdded {
        /// The backend's id of the item.
        id: String,
        /// The flags set.
        flags: Vec<PimFlag>,
    },
    /// Flags were cleared on an item.
    FlagsRemoved {
        /// The backend's id of the item.
        id: String,
        /// The flags cleared.
        flags: Vec<PimFlag>,
    },
}

/// A step of the watch's session.
#[derive(Debug)]
pub enum PimWatchSession {
    /// The session opened; the binding reads the collections. Not told of
    /// a session renewed ([`PimWatchEnd::Renew`]).
    Opened,
    /// The collections read, the binding waits for changes.
    Watching,
    /// The session failed; the watch tries again after `retry`.
    Lost {
        /// The failure, its code telling a lost connection from a refusal.
        error: PimError,
        /// The delay before the next try.
        retry: Duration,
    },
}

/// How a watch that did not fail ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimWatchEnd {
    /// The host interrupted its wait.
    Interrupted,
    /// The session served the watch, then went stale (a connection closed
    /// while it sat idle, a credential expired since): another one, its
    /// secret resolved again, resumes from the cursor at once.
    Renew,
}

/// One collection a watch follows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PimWatchCollection<'a> {
    /// Its domain: a mailbox, an address book or a calendar.
    pub domain: PimDomain,
    /// Its name or its id, as the backend reads it.
    pub name: &'a str,
}

/// What a watch follows.
#[derive(Clone, Debug)]
pub struct PimWatchParams<'a> {
    /// The collections, watched on one session.
    pub collections: &'a [PimWatchCollection<'a>],
    /// Read again every so often instead of waiting for the server, for a
    /// server whose own notification cannot be trusted; `None` waits.
    pub poll: Option<Duration>,
    /// How long one wait for the server lasts before it is renewed (an
    /// IMAP IDLE), the binding's own default when `None`; ignored by a
    /// binding whose wait needs no renewal, and when polling.
    pub idle: Option<Duration>,
}

/// The delays of [`pim_watch`] between two tries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PimWatchOptions {
    /// The first delay, doubled at each failure.
    pub floor: Duration,
    /// The longest delay.
    pub ceiling: Duration,
    /// How long a session lives to reset the delay to the floor.
    pub healthy: Duration,
}

impl Default for PimWatchOptions {
    fn default() -> Self {
        Self {
            floor: PIM_WATCH_FLOOR,
            ceiling: PIM_WATCH_CEILING,
            healthy: PIM_WATCH_HEALTHY,
        }
    }
}

/// What [`pim_watch`] asks: a secret command, the clock and its sleeps,
/// and the events it emits.
pub trait PimWatchIo: Yields<ProcessExec> + TimeIo + Emits<PimEvent> {}

impl<V: Yields<ProcessExec> + TimeIo + Emits<PimEvent>> PimWatchIo for V {}

/// A binding's watch of the collections it is given, on the session the
/// caller lends; one that cannot follow them all on one session (IMAP, more
/// than one mailbox) fails coded [`Unsupported`](PimErrorCode::Unsupported).
///
/// It runs until the host interrupts its wait
/// ([`PimWatchEnd::Interrupted`]), or fails. A binding whose session serves
/// one request after another ends with [`PimWatchEnd::Renew`] instead of
/// failing when the session that already served this watch went stale; it
/// SHALL fail when a session served nothing yet, so that two renewals never
/// follow each other without a reading between them.
///
/// It emits [`PimWatchSession::Watching`] once the collections are read,
/// then each batch of changes as [`PimEvent::Changes`], applied to the
/// cursor once emitted, so the cursor accounts for every change handed over
/// however the watch ends. The cursor is the binding's alone: it takes it
/// away before failing when the failure tells it no longer stands, and
/// keeps it otherwise. Given `None`, it reads the collections and sets the
/// cursor, emitting nothing; given a cursor the backend no longer
/// follows from, it reads the collection again, never failing for it, and
/// emits the difference when the ids of the old cursor still name the same
/// items (an expired JMAP state, a DAV sync token), or takes the reading
/// as a new cursor silently when they do not (an IMAP mailbox recreated
/// under another UIDVALIDITY). A failure from the network is coded
/// [`Disconnected`](PimErrorCode::Disconnected).
///
/// Its futures are `Send`; [`PimWatchLocal`] is the variant for a backend
/// whose are not, which every implementer of this one gets.
pub trait PimWatch<V>: PimBackend<Session: Send> + Send + Sync {
    /// What the binding knows of the collections, the caller's to keep.
    type Cursor: Send;

    /// Watches `params.collections` from `cursor`.
    fn watch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimWatchParams<'_>,
        cursor: &mut Option<Self::Cursor>,
    ) -> impl Future<Output = Result<PimWatchEnd>> + Send;
}

/// [`PimWatch`] for a backend whose futures are not `Send`, run by
/// blocking hosts only.
#[allow(async_fn_in_trait)]
pub trait PimWatchLocal<V>: PimBackend {
    /// What the binding knows of the collections.
    type Cursor;

    /// Watches `params.collections` from `cursor`, as [`PimWatch::watch`].
    async fn watch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimWatchParams<'_>,
        cursor: &mut Option<Self::Cursor>,
    ) -> Result<PimWatchEnd>;
}

impl<V, T: PimWatch<V>> PimWatchLocal<V> for T {
    type Cursor = <T as PimWatch<V>>::Cursor;

    async fn watch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimWatchParams<'_>,
        cursor: &mut Option<Self::Cursor>,
    ) -> Result<PimWatchEnd> {
        PimWatch::watch(self, io, session, params, cursor).await
    }
}

/// The delay before the next try, doubling from the floor to the ceiling.
struct Backoff {
    delay: Duration,
}

impl Backoff {
    /// The delay after a session that lived `lived`, back at the floor when
    /// it lived long enough, and the next one doubled.
    fn next(&mut self, opts: &PimWatchOptions, lived: Duration) -> Duration {
        if lived >= opts.healthy {
            self.delay = opts.floor;
        }

        let delay = self.delay;
        self.delay = delay.saturating_mul(2).min(opts.ceiling);
        delay
    }
}

macro_rules! pim_watch {
    ($(#[$doc:meta])* $name:ident, $session:ident, $watch:ident) => {
        $(#[$doc])*
        pub async fn $name<V, P>(
            io: Io<V>,
            endpoint: &mut P,
            memo: &mut PimMemo,
            params: &PimWatchParams<'_>,
            cursor: &mut Option<P::Cursor>,
            opts: PimWatchOptions,
        ) -> Result<()>
        where
            V: PimWatchIo,
            P: $session<V> + $watch<V>,
        {
            let mut backoff = Backoff { delay: opts.floor };

            loop {
                let started = io.now().await;
                let mut renewed = false;

                let err = loop {
                    if let Err(err) = $session::open(endpoint, io, memo).await {
                        break err;
                    }

                    if !renewed {
                        io.emit(PimEvent::Session(PimWatchSession::Opened)).await;
                    }

                    match $watch::watch(endpoint, io, memo, params, cursor).await {
                        Ok(PimWatchEnd::Interrupted) => return Ok(()),
                        Ok(PimWatchEnd::Renew) => renewed = true,
                        Err(err) => break err,
                    }
                };

                if let PimErrorCode::Unsupported = err.code {
                    return Err(err);
                }

                let lived = io.now().await.saturating_sub(started);
                let retry = backoff.next(&opts, lived);
                let lost = PimWatchSession::Lost { error: err, retry };
                io.emit(PimEvent::Session(lost)).await;

                if io.sleep(retry).await.is_err() {
                    return Ok(());
                }
            }
        }
    };
}

pim_watch!(
    /// Watches `params.collections` on `endpoint` until the host interrupts
    /// it, `Ok` then, or a failure coded
    /// [`Unsupported`](PimErrorCode::Unsupported).
    ///
    /// Each try opens the session through the endpoint, the secret read
    /// from `memo` or resolved there, emits [`PimWatchSession::Opened`],
    /// and runs the binding's watch from `cursor`, which the binding alone
    /// moves or takes away. After a failure, the watch emits
    /// [`PimWatchSession::Lost`] and sleeps before the next try, the delay
    /// doubling from `opts.floor` to `opts.ceiling`, back at the floor
    /// after a session that lived `opts.healthy`. A refused secret is tried
    /// again likewise.
    ///
    /// A session the binding asks to renew ([`PimWatchEnd::Renew`]) is
    /// opened again at once, its secret resolved again, neither `Lost` nor
    /// `Opened` emitted, and counts as the same one; failing to open, it is
    /// lost.
    ///
    /// Its future is `Send`; [`pim_watch_local`] is the variant for an
    /// endpoint whose futures are not.
    pim_watch,
    PimEndpointSession,
    PimEndpointWatch
);

pim_watch!(
    /// [`pim_watch`] for an endpoint whose futures are not `Send`.
    pim_watch_local,
    PimEndpointSessionLocal,
    PimEndpointWatchLocal
);

#[cfg(test)]
mod tests {
    use core::{
        pin::pin,
        sync::atomic::{AtomicUsize, Ordering},
        time::Duration,
    };

    use alloc::{
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    use io_free::{
        buffer::ReadBufferNone,
        io::Io,
        pump::{Pump, PumpState},
        vocab,
        vocab::{Emits, Yields},
    };
    use io_process::{ProcessExec, ProcessOutput};
    use io_time::{TimeNow, TimeSleep};
    use pimalaya_config::{command::CommandConfig, secret::Secret};
    use secrecy::SecretString;

    use crate::{
        capability::PimDomain,
        endpoint::{PimEndpoint, PimMemo},
        error::{PimError, PimErrorCode, Result},
        session::{PimBackend, PimSessionOpen},
        watch::*,
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Exec(ProcessExec),
            Now(TimeNow),
            Sleep(TimeSleep),
        }
        events: PimEvent
    }

    /// A binding whose first watch hands one arrival over then asks for
    /// another session, whose second loses its connection, whose third is
    /// refused and takes its cursor away, and whose fourth stops; its
    /// sessions opened are counted.
    #[derive(Default)]
    struct Steps {
        opened: AtomicUsize,
        calls: AtomicUsize,
        cursors: [AtomicUsize; 4],
    }

    impl PimBackend for Steps {
        type Session = ();
    }

    impl<V> PimSessionOpen<V> for Steps {
        async fn session_open(&self, _: Io<V>, _: Option<SecretString>) -> Result<()> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        async fn session_close(&self, _: Io<V>, (): ()) -> Result<()> {
            Ok(())
        }
    }

    impl<V: Emits<PimEvent>> PimWatch<V> for Steps {
        type Cursor = usize;

        async fn watch(
            &self,
            io: Io<V>,
            (): &mut (),
            _: &PimWatchParams<'_>,
            cursor: &mut Option<usize>,
        ) -> Result<PimWatchEnd> {
            let call = self.calls.fetch_add(1, Ordering::Relaxed);
            self.cursors[call].store(cursor.map_or(0, |n| n + 1), Ordering::Relaxed);
            io.emit(PimEvent::Session(PimWatchSession::Watching)).await;

            match call {
                0 => {
                    let added = PimChanges {
                        domain: PimDomain::Mail,
                        collection: String::from("INBOX"),
                        changes: vec![PimChange::Added(String::from("7"))],
                    };
                    io.emit(PimEvent::Changes(added)).await;
                    *cursor = Some(7);
                    Ok(PimWatchEnd::Renew)
                }
                1 => Err(PimError::new(PimErrorCode::Disconnected, "eof")),
                2 => {
                    *cursor = None;
                    Err(PimError::new(PimErrorCode::MailboxNotFound, "gone"))
                }
                _ => Ok(PimWatchEnd::Interrupted),
            }
        }
    }

    fn named(event: PimEvent) -> String {
        match event {
            PimEvent::Changes(batch) => format!("changes {}", batch.changes.len()),
            PimEvent::Session(PimWatchSession::Opened) => "opened".to_string(),
            PimEvent::Session(PimWatchSession::Watching) => "watching".to_string(),
            PimEvent::Session(PimWatchSession::Lost { error, retry }) => {
                format!("lost {} {}", error.code.name(), retry.as_secs())
            }
        }
    }

    /// A session renewed opens again at once, telling nothing but that it
    /// watches, and resolves its secret again; a session lost waits the
    /// delay; the cursor is the binding's, kept or taken away as it leaves
    /// it.
    #[test]
    fn a_watch_renews_silently_and_retries_from_the_cursor_left() {
        let command = CommandConfig::Shell(String::from("pass show test"));
        let secret = Secret::Command(command);
        let mut endpoint = PimEndpoint::new(Steps::default(), Some(secret));
        let (mut memo, mut cursor) = (PimMemo::new(), None);
        let inbox = PimWatchCollection {
            domain: PimDomain::Mail,
            name: "INBOX",
        };
        let params = PimWatchParams {
            collections: &[inbox],
            poll: None,
            idle: None,
        };
        let (output, seen, slept) = run(&mut endpoint, &mut memo, &params, &mut cursor);

        assert!(output.is_ok());
        assert_eq!(
            [
                "secret",
                "opened",
                "watching",
                "changes 1",
                "secret",
                "watching",
                "lost disconnected 2",
                "opened",
                "watching",
                "lost mailbox-not-found 4",
                "opened",
                "watching",
            ],
            seen[..]
        );
        assert_eq!(vec![2, 4], slept);

        let cursors = endpoint.config.cursors.each_ref();
        let cursors = cursors.map(|cursor| cursor.load(Ordering::Relaxed));
        assert_eq!([0, 8, 8, 0], cursors);
        assert_eq!(4, endpoint.config.opened.load(Ordering::Relaxed));
    }

    /// A watch the backend does not serve is returned, nothing tried
    /// again.
    #[test]
    fn an_unsupported_watch_stops() {
        struct Refusing;

        impl PimBackend for Refusing {
            type Session = ();
        }

        impl<V> PimSessionOpen<V> for Refusing {
            async fn session_open(&self, _: Io<V>, _: Option<SecretString>) -> Result<()> {
                Ok(())
            }

            async fn session_close(&self, _: Io<V>, (): ()) -> Result<()> {
                Ok(())
            }
        }

        impl<V> PimWatch<V> for Refusing {
            type Cursor = usize;

            async fn watch(
                &self,
                _: Io<V>,
                (): &mut (),
                _: &PimWatchParams<'_>,
                _: &mut Option<usize>,
            ) -> Result<PimWatchEnd> {
                Err(PimError::new(PimErrorCode::Unsupported, "no watch"))
            }
        }

        let mut endpoint = PimEndpoint::new(Refusing, None);
        let params = PimWatchParams {
            collections: &[],
            poll: None,
            idle: None,
        };
        let (output, seen, slept) = run(&mut endpoint, &mut PimMemo::new(), &params, &mut Some(1));

        assert_eq!("unsupported", output.unwrap_err().code.name());
        assert_eq!(["opened"], seen[..]);
        assert!(slept.is_empty());
    }

    /// Runs the watch, the clock at zero, every sleep let through and
    /// every command answered, named among the events: its output, the
    /// events and the seconds slept.
    fn run<C: PimSessionOpen<Hand> + PimWatch<Hand, Cursor = usize>>(
        endpoint: &mut PimEndpoint<C>,
        memo: &mut PimMemo,
        params: &PimWatchParams<'_>,
        cursor: &mut Option<usize>,
    ) -> (Result<()>, Vec<String>, Vec<u64>) {
        let io = Io::<Hand>::new();
        let watch = pim_watch(io, endpoint, memo, params, cursor, OPTS);
        let watch = pin!(watch);
        let mut pump = Pump::<Hand, _, _>::new(watch, ReadBufferNone::default());
        let mut seen = Vec::new();
        let mut slept = Vec::new();

        let output = loop {
            match pump.resume_with(|event| seen.push(named(event))) {
                PumpState::Yielded { request, answer } => match request {
                    HandYield::Now(()) => {
                        answer.reply(<Hand as Yields<TimeNow>>::reply(Duration::ZERO))
                    }
                    HandYield::Sleep(delay) => {
                        slept.push(delay.as_secs());
                        answer.reply(<Hand as Yields<TimeSleep>>::reply(Ok(())));
                    }
                    HandYield::Exec(_) => {
                        seen.push(String::from("secret"));
                        let output = ProcessOutput {
                            status: Some(0),
                            stdout: b"good".to_vec(),
                            stderr: Vec::new(),
                        };
                        answer.reply(<Hand as Yields<ProcessExec>>::reply(output));
                    }
                },
                PumpState::Complete(output) => break output,
            }
        };

        (output, seen, slept)
    }

    const OPTS: PimWatchOptions = PimWatchOptions {
        floor: Duration::from_secs(2),
        ceiling: Duration::from_secs(300),
        healthy: Duration::from_secs(60),
    };

    #[test]
    fn the_delay_doubles_up_to_the_ceiling() {
        let mut backoff = Backoff { delay: OPTS.floor };
        let delays: Vec<_> = (0..10)
            .map(|_| backoff.next(&OPTS, Duration::ZERO).as_secs())
            .collect();

        assert_eq!(vec![2, 4, 8, 16, 32, 64, 128, 256, 300, 300], delays);
    }

    #[test]
    fn a_healthy_session_resets_the_delay_to_the_floor() {
        let mut backoff = Backoff { delay: OPTS.floor };
        backoff.next(&OPTS, Duration::ZERO);
        backoff.next(&OPTS, Duration::ZERO);

        assert_eq!(OPTS.floor, backoff.next(&OPTS, OPTS.healthy));
        assert_eq!(Duration::from_secs(4), backoff.next(&OPTS, Duration::ZERO));
    }
}
