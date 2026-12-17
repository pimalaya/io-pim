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
//! [`mail::search::PimEnvelopeSearch`], [`mail::message::PimMessageGet`], [`mail::message::PimSubmit`],
//! [`mail::message::PimMessageAdd`],
//! [`mail::message::PimMessageCopy`], [`mail::message::PimMessageMove`],
//! [`mail::message::PimMessageDelete`],
//! [`mail::flag::PimFlagAdd`], [`mail::flag::PimFlagRemove`],
//! [`mail::flag::PimFlagSet`], [`mail::vacation::PimVacationGet`] and
//! [`mail::vacation::PimVacationSet`]. A protocol library implements the ones it
//! serves on a backend of its own, a plain value holding its
//! configuration and its session, bounding its impl by the requests it
//! asks; an application dispatches by hand over its enum of backends.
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

pub mod error;
pub mod mail;
pub mod sasl;
pub mod secret;
