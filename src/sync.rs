//! # Sync
//!
//! What a caller keeping a copy of a collection asks of a binding
//! ([`PimSync`]): the collection one page at a time, whole or as what
//! changed since a checkpoint, then the bodies of the items it lacks. A
//! binding compares nothing and decides no conflict: the caller does, and
//! writes back through the capabilities. An endpoint runs it
//! ([`PimEndpointSync`]) on the session it keeps.
//!
//! Bodies are handed over in pieces through the requests of the
//! [`PimSyncBody`] slot, which an application serves with
//! [`PimSyncBodies`] over its storage ([`PimSyncBodySink`]), so none is
//! held whole; an application that does not sync serves no such slot.

use core::future::Future;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
#[cfg(feature = "std")]
use std::collections::HashSet;

use chrono::{DateTime, Utc};
use io_free::{
    app::{self, Serve, ServeAsync},
    buffer::HostBuffers,
    forward::{self, Forward},
    io::Io,
    pump::Answer,
    slot::Route,
    vocab,
    vocab::{Fallible, Request, Yields},
};

use crate::{
    capability::PimDomain,
    endpoint::PimMemo,
    error::{PimError, Result},
    mail::flag::PimFlag,
    session::PimBackend,
};

/// What an enumeration asks.
#[derive(Clone, Copy)]
pub struct PimSyncParams<'a> {
    /// The domain of the collection.
    pub domain: PimDomain,
    /// The id of the collection: no name nor role is resolved.
    pub collection: &'a str,
    /// What is listed.
    pub listing: PimSyncListing<'a>,
    /// The dates listed, mail alone reading them.
    pub scope: PimSyncScope,
    /// What the caller holds of the collection already.
    pub held: PimSyncHeld<'a>,
    /// How many items a page holds at most, for a binding choosing it.
    pub size: usize,
}

/// What an enumeration lists. Checkpoints and cursors are bytes the binding
/// gave in an earlier page, which it alone reads.
#[derive(Clone, Copy, Debug)]
pub enum PimSyncListing<'a> {
    /// What changed since a checkpoint; a server that cannot say is listed
    /// as a round, from its first page.
    Delta(&'a [u8]),
    /// One page of a round over everything in the scope.
    Round {
        /// The cursor of the page before, `None` for the first page.
        cursor: Option<&'a [u8]>,
        /// Whether the round only widens the scope of an earlier one, whose
        /// checkpoint stands: none is answered.
        band: bool,
    },
    /// What arrived since an open round began, outside of the round.
    Head(PimSyncHead<'a>),
    /// These items alone, by id, for what names them; one the server no
    /// longer holds is left out.
    Items(&'a [&'a str]),
}

/// How what arrived during a round is listed.
#[derive(Clone, Copy, Debug)]
pub enum PimSyncHead<'a> {
    /// As a delta since the round's checkpoint.
    Delta(&'a [u8]),
    /// As the items dated from this instant, stating no removal.
    Band(DateTime<Utc>),
}

/// The heads a session lists.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PimSyncHeads {
    /// [`PimSyncHead::Delta`].
    pub delta: bool,
    /// [`PimSyncHead::Band`].
    pub band: bool,
}

/// The dates an enumeration covers, open where `None`.
///
/// A binding filtering on another date than the message's own widens it, and
/// says so ([`PimSyncPage::narrowed`]).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PimSyncScope {
    /// From this instant.
    pub since: Option<DateTime<Utc>>,
    /// Until this instant.
    pub until: Option<DateTime<Utc>>,
}

/// What the caller holds of a collection: a message it holds is listed with
/// its flags alone, nothing else of it being read.
#[derive(Clone, Copy)]
pub struct PimSyncHeld<'a> {
    /// The ids it holds.
    pub ids: &'a dyn PimSyncIds,
    /// The checkpoint they were listed under, by which a binding whose ids
    /// can be reassigned (an IMAP UIDVALIDITY) tells whether they stand.
    pub checkpoint: Option<&'a [u8]>,
    /// The scope of the last round listed to its end.
    pub coverage: Option<PimSyncScope>,
}

/// A set of ids the caller keeps in a type of its own.
pub trait PimSyncIds: Sync {
    /// Whether it holds `id`.
    fn holds(&self, id: &str) -> bool;

    /// Hands every id over, in any order.
    fn each(&self, id: &mut dyn FnMut(&str));
}

impl PimSyncIds for BTreeSet<String> {
    fn holds(&self, id: &str) -> bool {
        self.contains(id)
    }

    fn each(&self, id: &mut dyn FnMut(&str)) {
        self.iter().for_each(|held| id(held));
    }
}

impl<T: Sync> PimSyncIds for BTreeMap<String, T> {
    fn holds(&self, id: &str) -> bool {
        self.contains_key(id)
    }

    fn each(&self, id: &mut dyn FnMut(&str)) {
        self.keys().for_each(|held| id(held));
    }
}

#[cfg(feature = "std")]
impl PimSyncIds for HashSet<String> {
    fn holds(&self, id: &str) -> bool {
        self.contains(id)
    }

    fn each(&self, id: &mut dyn FnMut(&str)) {
        self.iter().for_each(|held| id(held));
    }
}

/// What an enumeration answers: a page, or why the caller starts again.
#[derive(Debug)]
pub enum PimSyncListed {
    /// One page.
    Page(PimSyncPage),
    /// The cursor or the checkpoint is no longer valid: start a round.
    CursorRejected,
    /// The position of the head is no longer valid: start the round again.
    HeadRejected,
    /// The server lists no such head: go on with the round.
    NoHead,
    /// The server gave every item another id (an IMAP UIDVALIDITY that
    /// moved): the ids held name nothing any more.
    Renumbered,
}

/// One page, and what it proves.
#[derive(Debug, Default)]
pub struct PimSyncPage {
    /// The items, in the server's order.
    pub items: Vec<PimSyncItem>,
    /// The ids the server states gone.
    pub gone: Vec<String>,
    /// Whether the page belongs to a round: once it ended, an item none of
    /// its pages listed is gone, but for what the fields below say.
    pub round: bool,
    /// Where the next page starts, `None` on the last: what the next
    /// [`PimSyncListing::Round`] takes, or the next
    /// [`PimSyncListing::Delta`] of a delta answered in several pages.
    pub cursor: Option<Vec<u8>>,
    /// Where the next delta starts, on the page the server gives it.
    pub checkpoint: Option<Vec<u8>>,
    /// Whether a filter on dates kept items out of the round: only the ids
    /// missing from `enumerated` are then gone.
    pub narrowed: bool,
    /// Every id of the collection, whatever the scope, on the last page of
    /// a narrowed round, when the server lists them.
    pub enumerated: Option<Vec<String>>,
    /// Whether the server cut the listing short, the items after the cut
    /// never listed.
    pub truncated: bool,
    /// The items the server listed with an error, by id, with the status it
    /// gave: neither listed nor gone. The checkpoint of a listing naming
    /// one is past its change, so a caller keeps the one it has.
    pub errored: Vec<(String, Option<u16>)>,
}

/// One item listed.
#[derive(Debug)]
pub struct PimSyncItem {
    /// The backend's id.
    pub id: String,
    /// Its flags as the server spells them, none for a card or an event.
    pub flags: Vec<PimFlag>,
    /// The version of its contents, `None` when they never change.
    pub revision: Option<String>,
    /// What the listing read of it.
    pub content: PimSyncContent,
}

/// What a listing read of an item, for the caller to name it.
#[derive(Debug, Eq, PartialEq)]
pub enum PimSyncContent {
    /// Nothing: the caller holds it, or its body alone names it.
    Bare,
    /// Header fields of a message, as they are in it.
    Header {
        /// The fields, a header block.
        bytes: Vec<u8>,
        /// The size of the message.
        size: Option<u64>,
        /// Whether it has an attachment, when the server says.
        attachment: Option<bool>,
    },
}

/// What a fetch asks: the bodies of `ids`.
#[derive(Clone, Copy, Debug)]
pub struct PimSyncFetchParams<'a> {
    /// The domain of the collection.
    pub domain: PimDomain,
    /// The id of the collection.
    pub collection: &'a str,
    /// The items.
    pub ids: &'a [&'a str],
}

/// A binding's side of a sync, on the session the caller lends.
///
/// Its futures are `Send`; [`PimSyncLocal`] is the variant for a backend
/// whose are not, which every implementer of this one gets.
pub trait PimSync<V>: PimBackend<Session: Send> + Send + Sync {
    /// The heads `session` lists while a round is open, none by default.
    fn heads(&self, _session: &Self::Session) -> PimSyncHeads {
        PimSyncHeads::default()
    }

    /// Lists one page. A failure of one item is told in the page, any other
    /// fails it whole, so that nothing missing reads as gone.
    fn enumerate(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncParams<'_>,
    ) -> impl Future<Output = Result<PimSyncListed>> + Send;

    /// Reads the bodies of `params.ids`, each handed over through the
    /// [`PimSyncBody`] requests, in any order: the ids the server no longer
    /// holds. An id neither handed over nor among them went unanswered,
    /// which the caller asks again alone.
    ///
    /// A body handed over whose end was not is to throw away. A request the
    /// caller's storage failed is given back as it failed.
    fn fetch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncFetchParams<'_>,
    ) -> impl Future<Output = Result<Vec<String>>> + Send;
}

/// [`PimSync`] for a backend whose futures are not `Send`, run by blocking
/// hosts only.
#[allow(async_fn_in_trait)]
pub trait PimSyncLocal<V>: PimBackend {
    /// The heads `session` lists, none by default.
    fn heads(&self, _session: &Self::Session) -> PimSyncHeads {
        PimSyncHeads::default()
    }

    /// Lists one page, as [`PimSync::enumerate`].
    async fn enumerate(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncParams<'_>,
    ) -> Result<PimSyncListed>;

    /// Reads bodies, as [`PimSync::fetch`].
    async fn fetch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncFetchParams<'_>,
    ) -> Result<Vec<String>>;
}

impl<V, T: PimSync<V>> PimSyncLocal<V> for T {
    fn heads(&self, session: &Self::Session) -> PimSyncHeads {
        PimSync::heads(self, session)
    }

    async fn enumerate(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncParams<'_>,
    ) -> Result<PimSyncListed> {
        PimSync::enumerate(self, io, session, params).await
    }

    async fn fetch(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimSyncFetchParams<'_>,
    ) -> Result<Vec<String>> {
        PimSync::fetch(self, io, session, params).await
    }
}

/// The binding's side of a sync on an endpoint, which opens the session
/// when none is kept.
///
/// Unlike after a capability, the session outlives a failure unless it is
/// lost: a sync goes through every collection of an account, and one the
/// server refuses is no reason to sign in again.
///
/// Its futures are `Send`; [`PimEndpointSyncLocal`] is the variant for an
/// endpoint whose are not.
pub trait PimEndpointSync<V>: Send {
    /// The heads the session kept lists, `None` when none is kept.
    fn heads(&self) -> Option<PimSyncHeads>;

    /// Runs [`PimSync::enumerate`].
    fn enumerate(
        &mut self,
        io: Io<V>,
        memo: &mut PimMemo,
        params: &PimSyncParams<'_>,
    ) -> impl Future<Output = Result<PimSyncListed>> + Send;

    /// Runs [`PimSync::fetch`].
    fn fetch(
        &mut self,
        io: Io<V>,
        memo: &mut PimMemo,
        params: &PimSyncFetchParams<'_>,
    ) -> impl Future<Output = Result<Vec<String>>> + Send;
}

/// [`PimEndpointSync`] for an endpoint whose futures are not `Send`.
#[allow(async_fn_in_trait)]
pub trait PimEndpointSyncLocal<V> {
    /// The heads the session kept lists, `None` when none is kept.
    fn heads(&self) -> Option<PimSyncHeads>;

    /// Runs [`PimSyncLocal::enumerate`].
    async fn enumerate(
        &mut self,
        io: Io<V>,
        memo: &mut PimMemo,
        params: &PimSyncParams<'_>,
    ) -> Result<PimSyncListed>;

    /// Runs [`PimSyncLocal::fetch`].
    async fn fetch(
        &mut self,
        io: Io<V>,
        memo: &mut PimMemo,
        params: &PimSyncFetchParams<'_>,
    ) -> Result<Vec<String>>;
}

macro_rules! pim_sync_body_request {
    ($($(#[$doc:meta])* $name:ident($params:ty);)*) => {
        $(
            $(#[$doc])*
            pub enum $name {}

            impl Request for $name {
                type Params = $params;
                type Output<'a> = Result<()>;
            }

            impl Route for $name {
                type Slot = PimSyncBody;
            }

            impl Fallible for $name {
                type Error = PimError;

                fn fail<'a>(err: PimError) -> Self::Output<'a> {
                    Err(err)
                }
            }

            impl Forward for $name {
                fn forward<V, W, B>(
                    io: Io<V>,
                    ask: $params,
                    answer: Answer<'_, W, B>,
                ) -> impl Future<Output = ()>
                where
                    V: Yields<Self>,
                    W: Yields<Self>,
                    B: HostBuffers,
                {
                    forward::owned::<Self, _, _, _, _>(io, ask, answer)
                }
            }
        )*
    };
}

pim_sync_body_request! {
    /// The body of the item of this id begins.
    PimSyncBodyStart(String);

    /// The next octets of the body begun.
    PimSyncBodyChunk(Vec<u8>);

    /// The body begun ended, with its revision when its contents can change
    /// and the server gave it beside them.
    PimSyncBodyEnd(Option<String>);
}

vocab! {
    PimSyncBody, PimSyncBodyYield, PimSyncBodyOutput {
        Start(PimSyncBodyStart),
        Chunk(PimSyncBodyChunk),
        End(PimSyncBodyEnd),
    }
}

/// What a [`PimSync::fetch`] asks to hand bodies over.
pub trait PimSyncBodyIo:
    Yields<PimSyncBodyStart> + Yields<PimSyncBodyChunk> + Yields<PimSyncBodyEnd>
{
}

impl<V: Yields<PimSyncBodyStart> + Yields<PimSyncBodyChunk> + Yields<PimSyncBodyEnd>> PimSyncBodyIo
    for V
{
}

/// Hands a whole body over, for a binding that read it so.
pub async fn pim_sync_body<V: PimSyncBodyIo>(
    io: Io<V>,
    id: String,
    body: Vec<u8>,
    revision: Option<String>,
) -> Result<()> {
    io.r#yield::<PimSyncBodyStart, _, _>(id, |reply| reply)
        .await?;
    io.r#yield::<PimSyncBodyChunk, _, _>(body, |reply| reply)
        .await?;
    io.r#yield::<PimSyncBodyEnd, _, _>(revision, |reply| reply)
        .await
}

/// The application's storage of the bodies a fetch hands over. A failure
/// fails the fetch.
pub trait PimSyncBodySink {
    /// The body of `id` begins.
    fn start(&mut self, id: String) -> Result<()>;

    /// The next octets of the body begun.
    fn write(&mut self, bytes: &[u8]) -> Result<()>;

    /// The body begun ended, at `revision`.
    fn end(&mut self, revision: Option<String>) -> Result<()>;
}

/// The module serving the [`PimSyncBody`] slot over the sink `S`.
#[derive(Debug, Default)]
pub struct PimSyncBodies<S> {
    /// Where the bodies go.
    pub sink: S,
}

impl<S: Default> app::Module<'_> for PimSyncBodies<S> {
    type Vocab = PimSyncBody;
    type View = ();

    fn new((): ()) -> Self {
        Self::default()
    }
}

impl<S: PimSyncBodySink, V: PimSyncBodyIo> Serve<PimSyncBody, V> for PimSyncBodies<S> {
    fn serve<B: HostBuffers>(&mut self, ask: PimSyncBodyYield, answer: Answer<'_, V, B>) {
        match ask {
            PimSyncBodyYield::Start(id) => {
                let started = self.sink.start(id);
                answer.reply(<V as Yields<PimSyncBodyStart>>::reply(started));
            }
            PimSyncBodyYield::Chunk(bytes) => {
                let written = self.sink.write(&bytes);
                answer.reply(<V as Yields<PimSyncBodyChunk>>::reply(written));
            }
            PimSyncBodyYield::End(revision) => {
                let ended = self.sink.end(revision);
                answer.reply(<V as Yields<PimSyncBodyEnd>>::reply(ended));
            }
        }
    }
}

impl<S: PimSyncBodySink, V: PimSyncBodyIo> ServeAsync<PimSyncBody, V> for PimSyncBodies<S> {
    async fn serve<B: HostBuffers>(&mut self, ask: PimSyncBodyYield, answer: Answer<'_, V, B>) {
        Serve::serve(self, ask, answer)
    }
}

#[cfg(test)]
mod tests {
    use core::pin::pin;

    use alloc::{
        collections::BTreeSet,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    use io_free::{
        app::Serve,
        buffer::ReadBufferNone,
        io::Io,
        pump::{Pump, PumpState},
        vocab,
    };
    use io_process::ProcessExec;
    use secrecy::SecretString;

    use crate::{
        capability::PimDomain,
        endpoint::{PimEndpoint, PimMemo},
        error::{PimError, PimErrorCode, Result},
        session::{PimBackend, PimSession, PimSessionOpen},
        sync::*,
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Exec(ProcessExec),
            Start(PimSyncBodyStart),
            Chunk(PimSyncBodyChunk),
            End(PimSyncBodyEnd),
        }
    }

    const IO: Io<Hand> = Io::new();

    struct Lines {
        lost: bool,
    }

    impl PimSession for Lines {
        fn is_lost(&self) -> bool {
            self.lost
        }
    }

    /// A source refusing `private`, losing its session on `cut`, and handing
    /// over two bodies of three.
    struct Source;

    impl PimBackend for Source {
        type Session = Lines;
    }

    impl<V> PimSessionOpen<V> for Source {
        async fn session_open(&self, _: Io<V>, _: Option<SecretString>) -> Result<Lines> {
            Ok(Lines { lost: false })
        }

        async fn session_close(&self, _: Io<V>, _: Lines) -> Result<()> {
            Ok(())
        }
    }

    impl<V: PimSyncBodyIo> PimSync<V> for Source {
        fn heads(&self, _: &Lines) -> PimSyncHeads {
            PimSyncHeads {
                delta: true,
                band: false,
            }
        }

        async fn enumerate(
            &self,
            _: Io<V>,
            session: &mut Lines,
            params: &PimSyncParams<'_>,
        ) -> Result<PimSyncListed> {
            session.lost = params.collection == "cut";
            match params.collection {
                "private" | "cut" => Err(PimError::new(PimErrorCode::Backend, "refused")),
                _ => Ok(PimSyncListed::NoHead),
            }
        }

        async fn fetch(
            &self,
            io: Io<V>,
            _: &mut Lines,
            params: &PimSyncFetchParams<'_>,
        ) -> Result<Vec<String>> {
            let (gone, held) = params.ids.split_last().unwrap();
            for id in held {
                let revision = Some(String::from("r1"));
                pim_sync_body(io, id.to_string(), b"body".to_vec(), revision).await?;
            }
            Ok(vec![gone.to_string()])
        }
    }

    /// The bodies written, the storage refusing the one of id `full`.
    #[derive(Default)]
    struct Shelf(Vec<String>);

    impl PimSyncBodySink for Shelf {
        fn start(&mut self, id: String) -> Result<()> {
            if id == "full" {
                return Err(PimError::new(PimErrorCode::Backend, "disk full"));
            }
            self.0.push(id);
            Ok(())
        }

        fn write(&mut self, bytes: &[u8]) -> Result<()> {
            let body = self.0.last_mut().unwrap();
            body.push_str(&format!(" {}", str::from_utf8(bytes).unwrap()));
            Ok(())
        }

        fn end(&mut self, revision: Option<String>) -> Result<()> {
            let body = self.0.last_mut().unwrap();
            body.push_str(&format!(" {}", revision.unwrap()));
            Ok(())
        }
    }

    /// Runs `coroutine`, its bodies served over a [`Shelf`].
    fn run<F: Future>(coroutine: F) -> (F::Output, Vec<String>) {
        let mut bodies = PimSyncBodies::<Shelf>::default();
        let mut buffer = ReadBufferNone::default();
        let coroutine = pin!(coroutine);
        let mut pump = Pump::<Hand, _, _>::new(coroutine, &mut buffer);

        loop {
            match pump.resume() {
                PumpState::Yielded { request, answer } => {
                    let ask = match request {
                        HandYield::Start(id) => PimSyncBodyYield::Start(id),
                        HandYield::Chunk(bytes) => PimSyncBodyYield::Chunk(bytes),
                        HandYield::End(revision) => PimSyncBodyYield::End(revision),
                        _ => panic!("no secret is asked"),
                    };
                    Serve::<PimSyncBody, _>::serve(&mut bodies, ask, answer);
                }
                PumpState::Complete(output) => break (output, bodies.sink.0),
            }
        }
    }

    fn enumerate(endpoint: &mut PimEndpoint<Source>, collection: &str) -> Result<PimSyncListed> {
        let ids = BTreeSet::new();
        let params = PimSyncParams {
            domain: PimDomain::Mail,
            collection,
            listing: PimSyncListing::Round {
                cursor: None,
                band: false,
            },
            scope: PimSyncScope::default(),
            held: PimSyncHeld {
                ids: &ids,
                checkpoint: None,
                coverage: None,
            },
            size: 10,
        };
        let mut memo = PimMemo::new();
        run(PimEndpointSync::enumerate(endpoint, IO, &mut memo, &params)).0
    }

    /// A collection refused leaves the session to the next one, unlike a
    /// session lost, which the next call opens again.
    #[test]
    fn a_refused_collection_keeps_the_session_open() {
        let mut endpoint = PimEndpoint::new(Source, None);
        assert_eq!(None, PimEndpointSync::<Hand>::heads(&endpoint));

        assert!(enumerate(&mut endpoint, "private").is_err());
        assert!(endpoint.is_open());
        assert!(PimEndpointSync::<Hand>::heads(&endpoint).unwrap().delta);

        assert!(enumerate(&mut endpoint, "cut").is_err());
        assert!(!endpoint.is_open());
        assert!(enumerate(&mut endpoint, "INBOX").is_ok());
        assert!(endpoint.is_open());
    }

    fn fetch(ids: &[&str]) -> (Result<Vec<String>>, Vec<String>) {
        let params = PimSyncFetchParams {
            domain: PimDomain::Contact,
            collection: "book",
            ids,
        };
        let mut endpoint = PimEndpoint::new(Source, None);
        let mut memo = PimMemo::new();
        run(PimEndpointSync::fetch(
            &mut endpoint,
            IO,
            &mut memo,
            &params,
        ))
    }

    #[test]
    fn a_fetch_hands_the_bodies_to_the_sink() {
        let (gone, bodies) = fetch(&["a", "b", "c"]);
        assert_eq!(["c"], gone.unwrap()[..]);
        assert_eq!(["a body r1", "b body r1"], bodies[..]);

        let (failed, bodies) = fetch(&["a", "full", "c"]);
        assert_eq!("disk full", failed.unwrap_err().text);
        assert_eq!(["a body r1"], bodies[..]);
    }
}
