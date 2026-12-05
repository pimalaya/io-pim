#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-pim
//!
//! The PIM domain of Pimalaya applications, written once over io-free:
//! domain requests named after pimdir's capabilities, the coroutines
//! that carry the business rules over them, and the bindings that let an
//! application answer each request with the backend it chose.
//!
//! ## Domain requests
//!
//! A domain request names what is asked of a backend, never how: a
//! message submitted ([`mail::submit`]), a message added to a collection
//! ([`mail::add`]). Each is named after the pimdir capability it serves
//! (STORAGE.md, Annex B), and its reply carries what the backend did
//! beyond it, such as filing its own copy of a sent message.
//!
//! ## Domain coroutines
//!
//! A domain coroutine yields domain requests only, never network or
//! process ones: [`mail::send`] submits a message and files its copy
//! unless the backend did. It holds the rules every application would
//! otherwise write again.
//!
//! ## Layers and bindings
//!
//! A backend serves a domain request with a layer: a coroutine over the
//! application's transport vocabulary, reached through a function
//! pointer. The application lists the layers its cargo features compile
//! in a registry, then binds each domain request of an account to
//! endpoints in its order of preference ([`binding`]).
//! [`mail::bound`] runs a domain coroutine, answering each of its
//! requests with the first bound layer serving it.
//!
//! io-pim depends on io-free only. It knows no protocol crate and
//! forwards no cargo feature: a protocol crate provides its layers, the
//! application picks them.

extern crate alloc;

pub mod binding;
pub mod error;
pub mod mail;
