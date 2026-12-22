//! # Run
//!
//! The capabilities run on an io-free app over [`PimBackends`], each
//! routed to its backend: [`PimRun`] for a blocking app, [`PimRunAsync`]
//! for an async one. Beside one method per capability, the sending of a
//! message with its copy filed ([`PimRun::send`]), and the closing and
//! keeping alive of every session kept.

use io_free::run::{Run, RunAsync};

use crate::{
    backends::PimBackends,
    capability::PimCapability,
    endpoint::{
        PimEndpointMessageFile, PimEndpointMessageFileLocal, PimEndpointSession,
        PimEndpointSessionLocal, PimEndpointSubmit, PimEndpointSubmitLocal, PimEndpointWatch,
        PimEndpointWatchLocal, PimMemo, PimSupports,
    },
    error::{PimError, Result},
    mail::message::{PimMessageAddParams, PimMessageFileParams, PimSubmitParams},
    watch::{PimWatchIo, PimWatchOptions, PimWatchParams, pim_watch, pim_watch_local},
};

/// What a send did with its copy.
#[derive(Debug)]
pub enum PimSent {
    /// Sent, no copy asked.
    Sent,
    /// Sent and its copy filed, under the id the backend names.
    Filed(Option<alloc::string::String>),
    /// Sent, its copy not filed for the error given.
    Unfiled(PimError),
}

/// The backends a send runs on: the sender, and the backend filing the
/// copy when one is asked, the sender first when it files.
fn send_positions<B: PimSupports>(
    backends: &PimBackends<B>,
    copy: bool,
) -> Result<(usize, Option<usize>)> {
    let sender = backends.position(&[PimCapability::Submit])?;

    if !copy {
        return Ok((sender, None));
    }

    let mut entries = backends.iter();
    let sender_files = entries
        .nth(sender)
        .is_some_and(|(_, backend)| backend.supports(PimCapability::MessageFile));

    let storage = match sender_files {
        true => sender,
        false => backends.position(&[PimCapability::MessageFile])?,
    };

    Ok((sender, Some(storage)))
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pim_run_traits {
    (
        {}
        $([
            $domain:ident $ep:ident $epl:ident $cap:ident $capl:ident $method:ident
            [$($route:ident)+] ($params:ty) ($out:ty)
        ])*
    ) => {
        /// The capabilities run on a blocking io-free app, each on the
        /// backend routing it.
        pub trait PimRun: Run {
            $(
                #[doc = concat!(
                    "Runs `", stringify!($cap), "` on the backend routing it."
                )]
                fn $method<B>(
                    &mut self,
                    backends: &mut PimBackends<B>,
                    params: &$params,
                ) -> Result<$out>
                where
                    B: PimSupports + $crate::endpoint::$epl<Self::Vocab>,
                {
                    let route = [$(PimCapability::$route),+];
                    let (backend, memo) = backends.route(&route)?;
                    self.run(|io| $crate::endpoint::$epl::$method(backend, io, memo, params))
                }
            )*

            /// Sends `message`, then files its copy as `copy` asks when
            /// given; refused before sending when no backend sends or none
            /// files the copy asked.
            fn send<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                message: &[u8],
                copy: Option<PimMessageAddParams<'_>>,
            ) -> Result<PimSent>
            where
                B: PimSupports
                    + PimEndpointSubmitLocal<Self::Vocab>
                    + PimEndpointMessageFileLocal<Self::Vocab>,
            {
                let (sender, storage) = send_positions(backends, copy.is_some())?;
                let params = PimSubmitParams { message };
                let Some((backend, memo)) = backends.at(sender) else {
                    return Err(PimError::new(PimErrorCode::Unsupported, PimCapability::Submit));
                };
                let sent = self.run(|io| PimEndpointSubmitLocal::submit(backend, io, memo, &params))?;

                let (Some(add), Some(storage)) = (copy, storage) else {
                    return Ok(PimSent::Sent);
                };

                let params = PimMessageFileParams { add, sent: &sent };
                let Some((backend, memo)) = backends.at(storage) else {
                    return Ok(PimSent::Sent);
                };
                let filed = self.run(|io| {
                    PimEndpointMessageFileLocal::message_file(backend, io, memo, &params)
                });

                match filed {
                    Ok(added) => Ok(PimSent::Filed(added.id)),
                    Err(err) => Ok(PimSent::Unfiled(err)),
                }
            }

            /// Opens, as a call would, the session of the backend routing
            /// one of `capabilities`.
            fn open<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                capabilities: &[PimCapability],
            ) -> Result<()>
            where
                B: PimSupports + PimEndpointSessionLocal<Self::Vocab>,
            {
                let (backend, memo) = backends.route(capabilities)?;
                self.run(|io| PimEndpointSessionLocal::open(backend, io, memo))
            }

            /// Closes every session kept, the first failure given back
            /// once all are closed.
            fn close<B>(&mut self, backends: &mut PimBackends<B>) -> Result<()>
            where
                B: PimEndpointSessionLocal<Self::Vocab>,
            {
                let mut closed = Ok(());
                for (_, backend) in backends.iter_mut() {
                    let result = self.run(|io| PimEndpointSessionLocal::close(backend, io));
                    closed = closed.and(result);
                }
                closed
            }

            /// Keeps every session kept alive, the first failure given
            /// back once all are tried.
            fn keep<B>(&mut self, backends: &mut PimBackends<B>) -> Result<()>
            where
                B: PimEndpointSessionLocal<Self::Vocab>,
            {
                let mut kept = Ok(());
                for (_, backend) in backends.iter_mut() {
                    let result = self.run(|io| PimEndpointSessionLocal::keep(backend, io));
                    kept = kept.and(result);
                }
                kept
            }

            /// Watches a collection on `endpoint`, its own endpoint sharing
            /// the account's `memo`, until the app interrupts it
            /// ([`pim_watch`](crate::watch::pim_watch)); its events reach
            /// the app's events module.
            fn watch<P>(
                &mut self,
                endpoint: &mut P,
                memo: &mut PimMemo,
                params: &PimWatchParams<'_>,
                cursor: &mut Option<P::Cursor>,
                opts: PimWatchOptions,
            ) -> Result<()>
            where
                Self::Vocab: PimWatchIo,
                P: PimEndpointSessionLocal<Self::Vocab> + PimEndpointWatchLocal<Self::Vocab>,
            {
                self.run(|io| pim_watch_local(io, endpoint, memo, params, cursor, opts))
            }
        }

        impl<R: Run> PimRun for R {}

        /// The capabilities run on an async io-free app, each on the
        /// backend routing it; every future is `Send`.
        pub trait PimRunAsync: RunAsync + Send {
            $(
                #[doc = concat!(
                    "Runs `", stringify!($cap), "` on the backend routing it."
                )]
                fn $method<B>(
                    &mut self,
                    backends: &mut PimBackends<B>,
                    params: &$params,
                ) -> impl Future<Output = Result<$out>> + Send
                where
                    B: PimSupports + $crate::endpoint::$ep<Self::Vocab>,
                {
                    async move {
                        let route = [$(PimCapability::$route),+];
                        let (backend, memo) = backends.route(&route)?;
                        self.run(|io| $crate::endpoint::$ep::$method(backend, io, memo, params)).await
                    }
                }
            )*

            /// Sends `message`, then files its copy, as [`PimRun::send`]
            /// does.
            fn send<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                message: &[u8],
                copy: Option<PimMessageAddParams<'_>>,
            ) -> impl Future<Output = Result<PimSent>> + Send
            where
                B: PimSupports
                    + PimEndpointSubmit<Self::Vocab>
                    + PimEndpointMessageFile<Self::Vocab>,
            {
                async move {
                    let (sender, storage) = send_positions(backends, copy.is_some())?;
                    let params = PimSubmitParams { message };
                    let Some((backend, memo)) = backends.at(sender) else {
                        return Err(PimError::new(PimErrorCode::Unsupported, PimCapability::Submit));
                    };
                    let sent = self.run(|io| PimEndpointSubmit::submit(backend, io, memo, &params));
                    let sent = sent.await?;

                    let (Some(add), Some(storage)) = (copy, storage) else {
                        return Ok(PimSent::Sent);
                    };

                    let params = PimMessageFileParams { add, sent: &sent };
                    let Some((backend, memo)) = backends.at(storage) else {
                        return Ok(PimSent::Sent);
                    };
                    let filed = self.run(|io| {
                        PimEndpointMessageFile::message_file(backend, io, memo, &params)
                    });

                    match filed.await {
                        Ok(added) => Ok(PimSent::Filed(added.id)),
                        Err(err) => Ok(PimSent::Unfiled(err)),
                    }
                }
            }

            /// Opens the session of the backend routing one of
            /// `capabilities`, as [`PimRun::open`] does.
            fn open<B>(
                &mut self,
                backends: &mut PimBackends<B>,
                capabilities: &[PimCapability],
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimSupports + PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let (backend, memo) = backends.route(capabilities)?;
                    self.run(|io| PimEndpointSession::open(backend, io, memo)).await
                }
            }

            /// Closes every session kept, as [`PimRun::close`] does.
            fn close<B>(
                &mut self,
                backends: &mut PimBackends<B>,
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let mut closed = Ok(());
                    for (_, backend) in backends.iter_mut() {
                        let result = self.run(|io| PimEndpointSession::close(backend, io));
                        closed = closed.and(result.await);
                    }
                    closed
                }
            }

            /// Keeps every session kept alive, as [`PimRun::keep`] does.
            fn keep<B>(
                &mut self,
                backends: &mut PimBackends<B>,
            ) -> impl Future<Output = Result<()>> + Send
            where
                B: PimEndpointSession<Self::Vocab>,
            {
                async move {
                    let mut kept = Ok(());
                    for (_, backend) in backends.iter_mut() {
                        let result = self.run(|io| PimEndpointSession::keep(backend, io));
                        kept = kept.and(result.await);
                    }
                    kept
                }
            }

            /// Watches a collection on `endpoint`, as [`PimRun::watch`]
            /// does.
            fn watch<P>(
                &mut self,
                endpoint: &mut P,
                memo: &mut PimMemo,
                params: &PimWatchParams<'_>,
                cursor: &mut Option<P::Cursor>,
                opts: PimWatchOptions,
            ) -> impl Future<Output = Result<()>> + Send
            where
                Self::Vocab: PimWatchIo,
                P: PimEndpointSession<Self::Vocab> + PimEndpointWatch<Self::Vocab>,
            {
                self.run(|io| pim_watch(io, endpoint, memo, params, cursor, opts))
            }
        }

        impl<R: RunAsync + Send> PimRunAsync for R {}
    };
}

use crate::error::PimErrorCode;

crate::__pim_capabilities!(__pim_run_traits {});

#[cfg(test)]
mod tests {
    use core::{
        pin::{Pin, pin},
        sync::atomic::{AtomicUsize, Ordering},
        task::{Context, Poll, Waker},
    };

    use alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    use io_free::{
        io::Io,
        run::{Run, RunAsync},
        vocab,
    };
    use io_process::ProcessExec;
    use secrecy::SecretString;

    use crate::{
        backends::PimBackends,
        capability::{PimCapabilities, PimCapability, PimSupport},
        collection::{PimItem, PimItemAddParams, PimItemListParams, PimItems},
        contact::{PimCardAdd, PimCardList},
        endpoint::{
            PimEndpoint, PimEndpointCardList, PimEndpointCardListLocal, PimMemo, PimSupports,
        },
        error::{PimError, PimErrorCode, Result},
        mail::search::{PimEnvelopeSearch, PimEnvelopeSearchParams, PimSearch},
        run::{PimRun, PimRunAsync, send_positions},
        session::{PimBackend, PimSessionOpen},
    };

    struct Serves(Vec<PimCapability>);

    impl PimSupports for Serves {
        fn supports(&self, capability: PimCapability) -> bool {
            self.0.contains(&capability)
        }
    }

    #[test]
    fn a_copy_is_filed_by_the_sender_when_it_files() {
        use PimCapability::*;
        let mut backends = PimBackends::new();
        backends.push("imap", Serves(Vec::from([MessageFile])));
        backends.push("graph", Serves(Vec::from([Submit, MessageFile])));
        assert_eq!((1, Some(1)), send_positions(&backends, true).unwrap());
        assert_eq!((1, None), send_positions(&backends, false).unwrap());
    }

    #[test]
    fn a_copy_is_filed_by_the_first_filing_backend_else_refused() {
        use PimCapability::*;
        let mut backends = PimBackends::new();
        backends.push("imap", Serves(Vec::from([MessageFile])));
        backends.push("smtp", Serves(Vec::from([Submit])));
        assert_eq!((1, Some(0)), send_positions(&backends, true).unwrap());
        let mut backends = PimBackends::new();
        backends.push("smtp", Serves(Vec::from([Submit])));
        assert!(send_positions(&backends, true).is_err());
        assert_eq!((0, None), send_positions(&backends, false).unwrap());
    }

    vocab! {
        Hand, HandYield, HandOutput {
            Exec(ProcessExec),
        }
    }

    const IO: Io<Hand> = Io::new();

    /// An app answering nothing: what it runs asks nothing.
    struct Host;

    impl Run for Host {
        type Vocab = Hand;

        fn pump<T>(&mut self, coroutine: Pin<&mut (dyn Future<Output = T> + '_)>) -> T {
            poll(coroutine)
        }
    }

    struct HostAsync;

    impl RunAsync for HostAsync {
        type Vocab = Hand;

        fn run<F, Fut>(&mut self, f: F) -> impl Future<Output = Fut::Output> + Send
        where
            F: FnOnce(Io<Hand>) -> Fut,
            Fut: Future + Send,
        {
            f(Io::new())
        }
    }

    fn poll<T>(future: impl Future<Output = T>) -> T {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("asked the host"),
        }
    }

    /// A mail binding knowing nothing of the other domains, counting the
    /// sessions it opens.
    #[derive(Default)]
    struct Mails {
        opened: AtomicUsize,
    }

    impl PimBackend for Mails {
        type Session = ();
    }

    impl PimCapabilities for Mails {
        const CAPABILITIES: &'static [(PimCapability, PimSupport)] =
            &[(PimCapability::EnvelopeList, PimSupport::Full)];
    }

    impl<V> PimSessionOpen<V> for Mails {
        async fn session_open(&self, _io: Io<V>, _secret: Option<SecretString>) -> Result<()> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        async fn session_close(&self, _io: Io<V>, _session: ()) -> Result<()> {
            Ok(())
        }
    }

    impl<V> PimEnvelopeSearch<V> for Mails {}

    fn search(mailbox: &str) -> PimEnvelopeSearchParams<'_> {
        const EVERY: PimSearch<'static> = PimSearch {
            filter: None,
            sort: None,
        };

        PimEnvelopeSearchParams {
            mailbox,
            search: &EVERY,
            page: 1,
            size: None,
            attachment: false,
        }
    }

    /// Naming a backend for what it does not serve is no way around what
    /// it declares.
    #[test]
    fn an_override_to_a_backend_not_serving_opens_no_session() {
        let mut backends = PimBackends::new();
        backends.push("imap", PimEndpoint::new(Mails::default(), None));
        backends.set_override(PimCapability::EnvelopeSearch, "imap");

        let found = Host.envelope_search(&mut backends, &search("INBOX"));
        assert!(matches!(found, Err(err) if matches!(err.code, PimErrorCode::Unsupported)));

        let params = search("INBOX");
        let mut host = HostAsync;
        let found = PimRunAsync::envelope_search(&mut host, &mut backends, &params);
        assert!(matches!(poll(found), Err(err) if matches!(err.code, PimErrorCode::Unsupported)));

        let imap = backends.get("imap").unwrap();
        assert_eq!(0, imap.config.opened.load(Ordering::Relaxed));
    }

    /// A contacts binding knowing nothing of mail, its book holding one
    /// card and one that does not read.
    #[derive(Default)]
    struct Cards {
        opened: AtomicUsize,
    }

    impl PimBackend for Cards {
        type Session = ();
    }

    impl PimCapabilities for Cards {
        const CAPABILITIES: &'static [(PimCapability, PimSupport)] = &[
            (PimCapability::CardList, PimSupport::Full),
            (PimCapability::EventList, PimSupport::Full),
        ];
    }

    impl<V> PimSessionOpen<V> for Cards {
        async fn session_open(&self, _io: Io<V>, _secret: Option<SecretString>) -> Result<()> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        async fn session_close(&self, _io: Io<V>, _session: ()) -> Result<()> {
            Ok(())
        }
    }

    impl<V> PimCardList<V> for Cards {
        async fn card_list(
            &self,
            _io: Io<V>,
            _session: &mut (),
            params: &PimItemListParams<'_>,
        ) -> Result<PimItems> {
            let card = PimItem {
                id: String::from("1"),
                collection: String::from(params.collection),
                ..PimItem::default()
            };
            let unread = PimError::new(PimErrorCode::CardUnreadable, "not a vCard");

            Ok(PimItems {
                items: Vec::from([card]),
                errors: Vec::from([(Some(String::from("2")), unread)]),
                ..PimItems::default()
            })
        }
    }

    impl<V> PimCardAdd<V> for Cards {}

    crate::pim_backend! {
        /// A mail binding and a contacts one, neither implementing the
        /// other's traits.
        enum Backend {
            /// Mail, the domain of a variant naming none.
            Mails(PimEndpoint<Mails>),
            /// Contacts.
            Cards(PimEndpoint<Cards>: contact),
        }
    }

    fn family() -> PimBackends<Backend> {
        let mut backends = PimBackends::new();
        let mails = PimEndpoint::new(Mails::default(), None);
        backends.push("imap", Backend::Mails(mails));
        let cards = PimEndpoint::new(Cards::default(), None);
        backends.push("carddav", Backend::Cards(cards));
        backends
    }

    /// The sessions the mail binding opened, then the contacts one.
    fn opened(backends: &PimBackends<Backend>) -> Vec<usize> {
        let opened = backends.iter().map(|(_, backend)| match backend {
            Backend::Mails(mails) => mails.config.opened.load(Ordering::Relaxed),
            Backend::Cards(cards) => cards.config.opened.load(Ordering::Relaxed),
        });
        opened.collect()
    }

    const CARDS: PimItemListParams<'static> = PimItemListParams {
        collection: "perso",
        skip: 0,
        take: None,
    };

    #[test]
    fn a_card_capability_runs_on_the_contacts_binding_alone() {
        let mut backends = family();

        let listed = Host.card_list(&mut backends, &CARDS).unwrap();
        assert_eq!("perso", listed.items[0].collection);
        assert_eq!(Some("2"), listed.errors[0].0.as_deref());

        let mut host = HostAsync;
        let listed = PimRunAsync::card_list(&mut host, &mut backends, &CARDS);
        assert_eq!(1, poll(listed).unwrap().items.len());

        assert_eq!(vec![0, 1], opened(&backends));
    }

    #[test]
    fn a_card_capability_named_for_the_mail_binding_opens_no_session() {
        let mut backends = family();
        backends.set_override(PimCapability::CardList, "imap");

        let listed = Host.card_list(&mut backends, &CARDS);
        assert!(matches!(listed, Err(err) if matches!(err.code, PimErrorCode::Unsupported)));
        assert_eq!(vec![0, 0], opened(&backends));
    }

    /// Its binding declares and leaves it at that: the variant does not
    /// name the calendars, so nothing runs on it.
    #[test]
    fn a_domain_a_variant_does_not_name_is_not_served() {
        let mut backends = family();
        assert!(!backends.supports(PimCapability::EventList));
        assert!(!backends.supports(PimCapability::EnvelopeSearch));
        assert!(backends.supports(PimCapability::EnvelopeList));

        let found = Host.envelope_search(&mut backends, &search("INBOX"));
        assert!(found.is_err());
        assert_eq!(vec![0, 0], opened(&backends));
    }

    /// Called past the routing, the variant refuses by itself.
    #[test]
    fn a_variant_refuses_another_domain_before_its_session() {
        let mut memo = PimMemo::new();
        let mut backend = Backend::Mails(PimEndpoint::new(Mails::default(), None));

        let listing = PimEndpointCardList::card_list(&mut backend, IO, &mut memo, &CARDS);
        let refused = poll(listing).unwrap_err();
        assert_eq!("unsupported: card.list", refused.to_string());

        let listing = PimEndpointCardListLocal::card_list(&mut backend, IO, &mut memo, &CARDS);
        assert!(poll(listing).is_err());

        let Backend::Mails(mails) = &backend else {
            panic!("another variant");
        };
        assert_eq!(0, mails.config.opened.load(Ordering::Relaxed));
    }

    /// The default of a capability a binding implements empty.
    #[test]
    fn a_capability_left_to_its_default_is_refused() {
        let params = PimItemAddParams {
            collection: "perso",
            contents: b"",
        };
        let added = poll(PimCardAdd::card_add(
            &Cards::default(),
            IO,
            &mut (),
            &params,
        ));
        assert_eq!("unsupported: card add", added.unwrap_err().to_string());
    }
}
