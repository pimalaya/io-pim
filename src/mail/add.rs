//! # Add
//!
//! The `mail.message.add` request: a message stored in a collection.

use alloc::{string::String, vec::Vec};

use io_free::vocab::Request;

use crate::{binding::PimLayer, error::PimError};

/// Adds a message to a collection (pimdir capability
/// `mail.message.add`).
pub enum PimMailAdd {}

impl Request for PimMailAdd {
    type Ask = PimMailAddParams;
    type Reply<'a> = Result<(), PimError>;
}

/// The message to add, and where.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PimMailAddParams {
    /// The collection receiving the message.
    pub collection: String,
    /// The message bytes.
    pub message: Vec<u8>,
    /// The flags the stored message starts with.
    pub flags: Vec<String>,
}

/// A layer serving [`PimMailAdd`] over the transport vocabulary `V`.
pub type PimMailAddLayer<V> = PimLayer<V, PimMailAddParams, ()>;
