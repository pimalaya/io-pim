#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-pim
//!
//! The contract between Pimalaya applications and the protocol libraries
//! serving their PIM capabilities, written once over io-free.
//!
//! ## Capabilities
//!
//! A capability is one trait, generic over the vocabulary of the host
//! running it, implemented on a binding's configuration
//! ([`session::PimBackend`]): its method takes the io-free
//! [`Io`](io_free::io::Io) token and the session the caller lends, and
//! refuses with [`error::PimErrorCode::Unsupported`] by default:
//! [`mail::mailbox::PimMailboxList`], [`mail::mailbox::PimMailboxCreate`],
//! [`mail::mailbox::PimMailboxRename`], [`mail::mailbox::PimMailboxDelete`],
//! [`mail::envelope::PimEnvelopeList`], [`mail::search::PimEnvelopeSearch`],
//! [`mail::message::PimMessageGet`], [`mail::message::PimSubmit`],
//! [`mail::message::PimMessageAdd`], [`mail::message::PimMessageCopy`],
//! [`mail::message::PimMessageMove`], [`mail::message::PimMessageDelete`],
//! [`mail::flag::PimFlagWrite`], [`mail::vacation::PimVacationGet`] and
//! [`mail::vacation::PimVacationSet`] for mail,
//! [`contact::PimAddressbookList`], [`contact::PimAddressbookCreate`],
//! [`contact::PimAddressbookUpdate`], [`contact::PimAddressbookDelete`],
//! [`contact::PimCardList`], [`contact::PimCardGet`],
//! [`contact::PimCardSearch`], [`contact::PimCardAdd`],
//! [`contact::PimCardUpdate`] and [`contact::PimCardDelete`] for contacts,
//! [`calendar::PimCalendarList`], [`calendar::PimCalendarCreate`],
//! [`calendar::PimCalendarUpdate`], [`calendar::PimCalendarDelete`],
//! [`calendar::PimEventList`], [`calendar::PimEventGet`],
//! [`calendar::PimEventSearch`], [`calendar::PimEventAdd`],
//! [`calendar::PimEventUpdate`] and [`calendar::PimEventDelete`] for
//! calendars. A protocol library implements those of the domains it
//! serves on its configuration, bounding each impl by the requests it
//! asks, those it does not serve left to the defaults. A capability takes
//! one params struct and answers one output struct
//! ([`mail::envelope::PimEnvelopeListParams`],
//! [`mail::envelope::PimEnvelopes`]).
//!
//! Each capability comes in two variants: the trait whose futures are
//! `Send`, which the bindings implement, and its local twin
//! ([`mail::envelope::PimEnvelopeListLocal`]) for a backend whose futures
//! are not, every implementer of the first implementing the second.
//!
//! ## Sessions
//!
//! A binding opens, keeps alive and closes its session
//! ([`session::PimSessionOpen`]), the password or token given in clear,
//! but never holds it. An [`endpoint::PimEndpoint`] does: it pairs a
//! binding's configuration with its secret (pimalaya-config's `Secret`,
//! resolved once) and the session it opened, kept across calls and closed
//! after a failure.
//!
//! ## Watch
//!
//! A binding follows collections on a lent session
//! ([`watch::PimWatch`]), emitting what changed as io-free events
//! ([`watch::PimEvent`]) and moving a cursor its caller lends;
//! [`watch::pim_watch`] runs it on its own endpoint, reopening the session
//! after each failure with a doubling delay, or at once when the binding
//! asks for a fresh one. [`run::PimRun::watch`] runs it on an app, whose
//! events module is handed the events.
//!
//! ## Sync
//!
//! A binding lists a collection for a caller keeping a copy of it
//! ([`sync::PimSync`]): a page of everything or what changed since a
//! checkpoint, then the bodies missing, handed over in pieces. An endpoint
//! runs it ([`sync::PimEndpointSync`]); comparing and merging are the
//! caller's.
//!
//! ## Backends
//!
//! An application lists its endpoints in an enum
//! ([`pim_backend!`](crate::pim_backend) delegates the capabilities of the
//! domains a variant names, mail when it names none, to the
//! variant held) and orders them in [`backends::PimBackends`], keyed by a
//! [`backends::BackendId`]: a capability runs on the backend an override
//! names, else on the first serving it. [`run::PimRun`] and
//! [`run::PimRunAsync`] run them on an io-free app, the send filing its
//! copy where it can. A [`client::PimClient`] pairs an app with its
//! backends; behind `std`, a `pool::PimPool` lends clients to threads
//! or tasks.
//!
//! ## Declarations
//!
//! What a backend serves is also data, known without connecting:
//! [`capability`] names every capability, the options of the envelope
//! search and the levels a backend serves them at, and each binding
//! declares its rows ([`capability::PimCapabilities`]). An application
//! refuses, documents and lists a capability off them.
//!
//! ## Results
//!
//! Every method fails with the one [`error::PimError`]: a stable code and
//! the text the user reads. A partial success has a type of its own, such
//! as [`mail::mailbox::PimMailboxes`], carrying the error of each item
//! beside the items read.
//!
//! ## Mail rules
//!
//! [`mail`] holds the types the capabilities exchange and the rules every
//! binding reads them by: flags, header values and attachment marks.
//!
//! ## Collections of items
//!
//! [`collection`] holds what contacts and calendars share: a collection,
//! the items in it, whose contents (a vCard, an iCalendar) a binding
//! carries unparsed, and what a backend did beside what was asked, as
//! data ([`collection::PimNote`]).
//!
//! ## Credentials
//!
//! [`sasl::PimSasl`] holds a SASL mechanism and who authenticates; the
//! credentials are built with the secret in clear when a session opens.

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[macro_use]
mod macros;

pub mod backends;
pub mod calendar;
pub mod capability;
pub mod client;
pub mod collection;
pub mod contact;
pub mod endpoint;
pub mod error;
pub mod mail;
#[cfg(feature = "std")]
pub mod pool;
pub mod run;
pub mod sasl;
pub mod session;
pub mod sync;
pub mod watch;
