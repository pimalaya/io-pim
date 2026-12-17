//! # Backend
//!
//! The backends of an application as one enum, [`pim_backends!`]: one
//! variant per backend listed, each under its own `cfg`, every capability
//! of the contract and [`PimSession`](crate::session::PimSession)
//! implemented by delegation for the vocabulary the application names,
//! and the capabilities each compiled backend declares
//! ([`PimCapabilities`](crate::capability::PimCapabilities)).

use alloc::string::String;

use io_free::io::Io;

/// The io-free token, as the code [`pim_backends!`] writes names it.
#[doc(hidden)]
pub type PimBackendIo<V> = Io<V>;

/// A string, as the code [`pim_backends!`] writes names it.
#[doc(hidden)]
pub type PimBackendString = String;

/// Declares an application's backends: the enum, one variant per line, a
/// line taking the backend's type, the name the application spells it by
/// and the `cfg` attributes building it.
///
/// The enum implements, for the vocabulary named after `for`, every
/// capability of the contract and
/// [`PimSession`](crate::session::PimSession) by handing the call to its
/// backend, which therefore implements them all, those it does not serve
/// with the contract's defaults. It also gets:
///
/// - `DECLARED`, the name and the capability rows of each backend this
///   build compiles, in the order listed;
/// - `LEFT_OUT`, the name of each backend this build leaves out;
/// - `name`, the name of the backend it holds.
///
/// ```rust,ignore
/// io_pim::pim_backends! {
///     /// The backends of the application.
///     pub enum Backends for AppVocab {
///         #[cfg(feature = "imap")]
///         Imap(ImapPimBackend) as "imap",
///         #[cfg(feature = "smtp")]
///         Smtp(SmtpPimBackend) as "smtp",
///     }
/// }
/// ```
#[macro_export]
macro_rules! pim_backends {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident for $vocab:ty {
            $(
                $(#[cfg($cfg:meta)])*
                $variant:ident($backend:ty) as $label:literal
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[allow(clippy::large_enum_variant)]
        $vis enum $name {
            $(
                #[doc = concat!("The `", $label, "` backend.")]
                $(#[cfg($cfg)])*
                $variant($backend),
            )*
        }

        impl $name {
            /// The name and the capabilities of each backend this build
            /// compiles, in the order listed.
            pub const DECLARED: &'static [(
                &'static str,
                &'static [(
                    $crate::capability::PimCapability,
                    $crate::capability::PimSupport,
                )],
            )] = &[
                $(
                    $(#[cfg($cfg)])*
                    (
                        $label,
                        <$backend as $crate::capability::PimCapabilities>::CAPABILITIES,
                    ),
                )*
            ];

            /// The name of each backend this build leaves out.
            pub const LEFT_OUT: &'static [&'static str] = &[
                $(
                    #[cfg(not(all($($cfg),*)))]
                    $label,
                )*
            ];

            /// The name of the backend held.
            pub fn name(&self) -> &'static str {
                match *self {
                    $(
                        $(#[cfg($cfg)])*
                        Self::$variant(_) => $label,
                    )*
                }
            }
        }

        $crate::pim_backends!(@all $name, $vocab, [$({ [$($cfg),*] $variant })*]);
    };

    (@all $name:ident, $vocab:ty, $variants:tt) => {
        impl $crate::session::PimSession<$vocab> for $name {
            #[allow(unused_variables)]
            async fn session_open(
                &mut self,
                io: $crate::backend::PimBackendIo<$vocab>,
            ) -> $crate::error::Result<()> {
                $crate::pim_backends!(
                    @arms self, [ref mut],
                    [$crate::session::PimSession::<$vocab>::session_open],
                    [io], [.await], $variants, []
                )
            }

            #[allow(unused_variables)]
            async fn session_keep(
                &mut self,
                io: $crate::backend::PimBackendIo<$vocab>,
            ) -> $crate::error::Result<()> {
                $crate::pim_backends!(
                    @arms self, [ref mut],
                    [$crate::session::PimSession::<$vocab>::session_keep],
                    [io], [.await], $variants, []
                )
            }

            fn session_lost(&self) -> bool {
                $crate::pim_backends!(
                    @arms self, [ref],
                    [$crate::session::PimSession::<$vocab>::session_lost],
                    [], [], $variants, []
                )
            }
        }

        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::mailbox::PimMailboxList]
            mailbox_list(counts: bool) -> $crate::mail::mailbox::PimMailboxes
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::mailbox::PimMailboxCreate]
            mailbox_create(name: &str, parent: Option<&str>)
                -> (Option<$crate::backend::PimBackendString>, $crate::backend::PimBackendString)
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::mailbox::PimMailboxRename]
            mailbox_rename(mailbox: &str, name: &str)
                -> (Option<$crate::backend::PimBackendString>, $crate::backend::PimBackendString)
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::mailbox::PimMailboxDelete]
            mailbox_delete(mailbox: &str) -> $crate::backend::PimBackendString
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::envelope::PimEnvelopeList]
            envelope_list(mailbox: &str, page: u32, size: Option<u32>, attachment: bool)
                -> $crate::mail::envelope::PimEnvelopes
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::search::PimEnvelopeSearch]
            envelope_search(
                mailbox: &str,
                search: &$crate::mail::search::PimSearch<'_>,
                page: u32,
                size: Option<u32>,
                attachment: bool
            ) -> $crate::mail::envelope::PimEnvelopes
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimMessageGet]
            message_get(mailbox: &str, id: &str, seen: bool) -> $crate::mail::message::PimMessage
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimSubmit]
            submit(message: &[u8]) -> ()
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimMessageAdd]
            message_add(mailbox: &str, message: &[u8], flags: &[$crate::mail::flag::PimFlag])
                -> Option<$crate::backend::PimBackendString>,
            message_file(mailbox: &str, message: &[u8], flags: &[$crate::mail::flag::PimFlag])
                -> Option<$crate::backend::PimBackendString>
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimMessageCopy]
            message_copy(from: &str, to: &str, ids: &[&str])
                -> $crate::mail::message::PimMessagesDone
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimMessageMove]
            message_move(from: &str, to: &str, ids: &[&str])
                -> $crate::mail::message::PimMessagesDone
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::message::PimMessageDelete]
            message_delete(mailbox: &str, ids: &[&str], trash: Option<&str>)
                -> Option<$crate::mail::message::PimMessagesDeleted>
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::flag::PimFlagWrite]
            flag_write(
                mailbox: &str,
                ids: &[&str],
                flags: &[$crate::mail::flag::PimFlag],
                op: $crate::mail::flag::PimFlagOp
            ) -> $crate::mail::flag::PimFlagged
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::vacation::PimVacationGet]
            vacation_get() -> $crate::mail::vacation::PimVacation
        );
        $crate::pim_backends!(
            @impl $name, $vocab, $variants,
            [$crate::mail::vacation::PimVacationSet]
            vacation_set(patch: $crate::mail::vacation::PimVacationPatch)
                -> $crate::mail::vacation::PimVacation
        );
    };

    (@impl $name:ident, $vocab:ty, $variants:tt, [$($trait:tt)*] $($methods:tt)*) => {
        impl $($trait)*<$vocab> for $name {
            $crate::pim_backends!(@methods $vocab, $variants, [$($trait)*] $($methods)*);
        }
    };

    (
        @methods $vocab:ty, $variants:tt, [$($trait:tt)*]
        $method:ident($($arg:ident: $ty:ty),*) -> $out:ty $(, $($rest:tt)*)?
    ) => {
        #[allow(unused_variables)]
        async fn $method(
            &mut self,
            io: $crate::backend::PimBackendIo<$vocab>,
            $($arg: $ty),*
        ) -> $crate::error::Result<$out> {
            $crate::pim_backends!(
                @arms self, [ref mut], [$($trait)*::<$vocab>::$method],
                [io, $($arg),*], [.await], $variants, []
            )
        }

        $crate::pim_backends!(@methods $vocab, $variants, [$($trait)*] $($($rest)*)?);
    };

    (@methods $vocab:ty, $variants:tt, [$($trait:tt)*]) => {};

    (
        @arms $self:tt, [$($bind:tt)*], [$($call:tt)*], [$($arg:tt)*], [$($post:tt)*],
        [{ [$($cfg:meta),*] $variant:ident } $($rest:tt)*], [$($arms:tt)*]
    ) => {
        $crate::pim_backends!(
            @arms $self, [$($bind)*], [$($call)*], [$($arg)*], [$($post)*], [$($rest)*],
            [
                $($arms)*
                $(#[cfg($cfg)])*
                Self::$variant($($bind)* backend) => $($call)*(backend, $($arg)*)$($post)*,
            ]
        )
    };

    (@arms $self:tt, $bind:tt, $call:tt, $arg:tt, $post:tt, [], [$($arms:tt)*]) => {
        match *$self {
            $($arms)*
        }
    };
}

#[cfg(test)]
mod tests {
    use core::{
        future::Future,
        pin::Pin,
        task::{Context, Poll, Waker},
    };

    use alloc::{string::String, vec, vec::Vec};

    use io_free::{io::Io, run::Run, vocab};

    use crate::{
        capability::{PimCapabilities, PimCapability, PimSupport},
        error::Result,
        mail::{
            envelope::PimEnvelopeList,
            flag::PimFlagWrite,
            mailbox::{
                PimMailbox, PimMailboxCreate, PimMailboxDelete, PimMailboxList, PimMailboxRename,
                PimMailboxes,
            },
            message::{
                PimMessageAdd, PimMessageCopy, PimMessageDelete, PimMessageGet, PimMessageMove,
                PimSubmit,
            },
            search::{PimEnvelopeSearch, PimSearchMatch},
            send::PimMessageSendOutput,
            vacation::{PimVacationGet, PimVacationSet},
        },
        run::PimRun,
        session::PimSession,
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Match(PimSearchMatch),
        }
    }

    /// Runs coroutines asking nothing of the host.
    struct Hands;

    impl Run for Hands {
        type Vocab = Hand;

        fn pump<T>(&mut self, coroutine: Pin<&mut (dyn Future<Output = T> + '_)>) -> T {
            let mut cx = Context::from_waker(Waker::noop());
            match coroutine.poll(&mut cx) {
                Poll::Ready(output) => output,
                Poll::Pending => panic!("the backend asked the host"),
            }
        }
    }

    /// A store listing one mailbox and adding messages, its session lost
    /// once kept alive.
    #[derive(Default)]
    struct Store {
        added: Vec<String>,
        lost: bool,
    }

    impl PimCapabilities for Store {
        const CAPABILITIES: &'static [(PimCapability, PimSupport)] = &[
            (PimCapability::MailboxList, PimSupport::Full),
            (PimCapability::MessageAdd, PimSupport::Partial("no id")),
        ];
    }

    impl PimSession<Hand> for Store {
        async fn session_keep(&mut self, _io: Io<Hand>) -> Result<()> {
            self.lost = true;
            Ok(())
        }

        fn session_lost(&self) -> bool {
            self.lost
        }
    }

    impl PimMailboxList<Hand> for Store {
        async fn mailbox_list(&mut self, _io: Io<Hand>, _counts: bool) -> Result<PimMailboxes> {
            let inbox = PimMailbox {
                id: String::from("1"),
                name: String::from("INBOX"),
                role: None,
                total: None,
                unread: None,
            };
            let errors = Vec::new();
            Ok(PimMailboxes {
                mailboxes: vec![inbox],
                errors,
            })
        }
    }

    impl PimMessageAdd<Hand> for Store {
        async fn message_add(
            &mut self,
            _io: Io<Hand>,
            mailbox: &str,
            _message: &[u8],
            _flags: &[crate::mail::flag::PimFlag],
        ) -> Result<Option<String>> {
            self.added.push(String::from(mailbox));
            Ok(None)
        }
    }

    impl PimMailboxCreate<Hand> for Store {}
    impl PimMailboxRename<Hand> for Store {}
    impl PimMailboxDelete<Hand> for Store {}
    impl PimEnvelopeList<Hand> for Store {}
    impl PimEnvelopeSearch<Hand> for Store {}
    impl PimMessageGet<Hand> for Store {}
    impl PimSubmit<Hand> for Store {}
    impl PimMessageCopy<Hand> for Store {}
    impl PimMessageMove<Hand> for Store {}
    impl PimMessageDelete<Hand> for Store {}
    impl PimFlagWrite<Hand> for Store {}
    impl PimVacationGet<Hand> for Store {}
    impl PimVacationSet<Hand> for Store {}

    /// A sender submitting only, counting its submissions.
    #[derive(Default)]
    struct Sender {
        sent: usize,
    }

    impl PimCapabilities for Sender {
        const CAPABILITIES: &'static [(PimCapability, PimSupport)] =
            &[(PimCapability::Submit, PimSupport::Full)];
    }

    impl PimSubmit<Hand> for Sender {
        async fn submit(&mut self, _io: Io<Hand>, _message: &[u8]) -> Result<()> {
            self.sent += 1;
            Ok(())
        }
    }

    impl PimSession<Hand> for Sender {}
    impl PimMailboxList<Hand> for Sender {}
    impl PimMailboxCreate<Hand> for Sender {}
    impl PimMailboxRename<Hand> for Sender {}
    impl PimMailboxDelete<Hand> for Sender {}
    impl PimEnvelopeList<Hand> for Sender {}
    impl PimEnvelopeSearch<Hand> for Sender {}
    impl PimMessageGet<Hand> for Sender {}
    impl PimMessageAdd<Hand> for Sender {}
    impl PimMessageCopy<Hand> for Sender {}
    impl PimMessageMove<Hand> for Sender {}
    impl PimMessageDelete<Hand> for Sender {}
    impl PimFlagWrite<Hand> for Sender {}
    impl PimVacationGet<Hand> for Sender {}
    impl PimVacationSet<Hand> for Sender {}

    /// A backend no build compiles.
    #[cfg(any())]
    struct Gone;

    crate::pim_backends! {
        /// The backends of the test.
        enum Backends for Hand {
            Store(Store) as "store",
            #[cfg(any())]
            Gone(Gone) as "gone",
            Sender(Sender) as "sender",
        }
    }

    #[test]
    fn a_build_declares_what_it_compiles_and_names_what_it_leaves_out() {
        let names = Vec::from_iter(Backends::DECLARED.iter().map(|(name, _)| *name));
        assert_eq!(vec!["store", "sender"], names);
        assert_eq!(Store::CAPABILITIES, Backends::DECLARED[0].1);
        assert_eq!(&["gone"], Backends::LEFT_OUT);
        assert_eq!("sender", Backends::Sender(Sender::default()).name());
    }

    #[test]
    fn a_capability_reaches_the_backend_held() {
        let mut store = Backends::Store(Store::default());
        let listed = Hands.pim_mailbox_list(&mut store, false).unwrap();
        assert_eq!("INBOX", listed.mailboxes[0].name);

        let mut sender = Backends::Sender(Sender::default());
        let Err(err) = Hands.pim_mailbox_list(&mut sender, false) else {
            panic!("the sender listed mailboxes");
        };
        assert_eq!("unsupported", err.code.name());
        assert_eq!("mailbox list", err.text);

        let Err(err) = Hands.pim_flag_set(&mut sender, "INBOX", &["1"], &[]) else {
            panic!("the sender set flags");
        };
        assert_eq!("flag set", err.text);
    }

    #[test]
    fn a_session_is_asked_of_the_backend_held() {
        let mut store = Backends::Store(Store::default());
        assert!(!store.session_lost());
        Hands.pim_session_open(&mut store).unwrap();
        Hands.pim_session_keep(&mut store).unwrap();
        assert!(store.session_lost());

        let mut sender = Backends::Sender(Sender::default());
        Hands.pim_session_keep(&mut sender).unwrap();
        assert!(!sender.session_lost());
    }

    #[test]
    fn a_send_submits_through_the_sender_and_files_in_the_storage() {
        let mut sender = Backends::Sender(Sender::default());
        let mut store = Backends::Store(Store::default());
        let copy = Some(("Sent", [].as_slice()));
        let sent = Hands.pim_message_send(Some(&mut sender), Some(&mut store), b"hi", copy);

        assert!(matches!(sent, Ok(PimMessageSendOutput::Filed(None))));
        let (Backends::Sender(sender), Backends::Store(store)) = (sender, store) else {
            panic!("the backends moved");
        };
        assert_eq!(1, sender.sent);
        assert_eq!(vec![String::from("Sent")], store.added);
    }
}
