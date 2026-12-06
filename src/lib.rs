#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-pim
//!
//! The PIM capabilities Pimalaya applications ask of their backends,
//! written once over io-free, as a catalogue an application and a
//! library both read.
//!
//! ## Catalogue
//!
//! A capability is a name pimdir defines ([`capability`]), such as
//! `mail.submit`. The trait [`pim::Pim`] holds one method per capability
//! of every domain, each refusing by default with
//! [`error::PimError::Unsupported`], so that adding a capability breaks
//! no backend. Its methods name no protocol, no session and no io-free
//! token: a backend keeps those to itself.
//!
//! ## Libraries and applications
//!
//! A protocol library maps the capabilities it serves to functions of
//! its own with [`pim_impl!`], which writes the methods and the list
//! [`pim::Pim::capabilities`] returns from the same lines. An
//! application declares the backends it compiles in as one enum with
//! [`pim_backend!`], and its secret sources with [`pim_secret!`]; it
//! converts its configuration into each backend, orders them by
//! preference, and answers the I/O requests of its vocabulary.
//!
//! ## Domain coroutines
//!
//! A domain coroutine holds the rules every application would write
//! again, over any [`pim::Pim`]: [`mail::send::pim_mail_send`] submits a
//! message and files its copy. Each states what it needs, checked before
//! any I/O.
//!
//! ## Secrets and pools
//!
//! A backend resolves its credentials itself, through a [`secret`]
//! source yielding only I/O requests, when it opens a session. A
//! [`pool::PimPool`] hands out backend instances, one while none
//! authenticated, then as many as its maximum per take, for an application
//! running one job or many at once.
//!
//! ## Features
//!
//! `std` adds [`secret::memo`], the memo resolving a secret command once
//! for every backend naming it, as long as two resolutions do not run at
//! once.

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod capability;
pub mod error;
pub mod mail;
pub mod pim;
pub mod pool;
pub mod secret;
