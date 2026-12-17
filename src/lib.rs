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
//! running it, its method taking the io-free [`Io`](io_free::io::Io)
//! token and refusing with [`error::PimErrorCode::Unsupported`] by
//! default: [`mail::mailbox::PimMailboxList`],
//! [`mail::mailbox::PimMailboxCreate`], [`mail::mailbox::PimMailboxRename`],
//! [`mail::mailbox::PimMailboxDelete`], [`mail::envelope::PimEnvelopeList`],
//! [`mail::search::PimEnvelopeSearch`], [`mail::message::PimMessageGet`],
//! [`mail::message::PimSubmit`], [`mail::message::PimMessageAdd`],
//! [`mail::message::PimMessageCopy`], [`mail::message::PimMessageMove`],
//! [`mail::message::PimMessageDelete`], [`mail::flag::PimFlagAdd`],
//! [`mail::flag::PimFlagRemove`], [`mail::flag::PimFlagSet`],
//! [`mail::vacation::PimVacationGet`] and
//! [`mail::vacation::PimVacationSet`]. A protocol library implements them
//! all on a backend of its own, a plain value holding its configuration
//! and its session, bounding each impl by the requests it asks, those it
//! does not serve left to the defaults.
//!
//! ## Declarations
//!
//! What a backend serves is also data, known without connecting:
//! [`capability`] names every capability, the options of the envelope
//! search and the levels a backend serves them at, and each binding
//! declares its rows ([`capability::PimCapabilities`]). An application
//! refuses, documents and lists a capability off them.
//!
//! ## Sessions
//!
//! A backend keeping a session between calls says when it opens, how it
//! stays alive and whether it was lost ([`session::PimSession`]); an
//! application keeping its backends across commands drops them once a
//! command fails or loses its session ([`session::PimKept`]).
//!
//! ## Applications
//!
//! An application lists its backends with [`pim_backends!`]: one enum,
//! every capability and the session implemented by delegation, and the
//! rows of each backend compiled. It runs the capabilities on its
//! catalogue through [`run::PimRun`]; an account sending through one
//! backend and storing in another composes both with
//! [`mail::send::pim_message_send`], the copy being the application's
//! decision.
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
//! ## Credentials
//!
//! [`sasl::PimSasl`] holds a SASL mechanism and its credentials, the
//! secret named by a [`secret::PimSecretKey`]. A binding asks the host
//! for a secret when it opens a session, [`secret::PimSecretGet`], and
//! tells it of a refused one, [`secret::PimSecretForget`]: how the host
//! obtains and keeps a secret is its own.

extern crate alloc;

pub mod backend;
pub mod capability;
pub mod error;
pub mod mail;
pub mod run;
pub mod sasl;
pub mod secret;
pub mod session;
