//! # Message add
//!
//! The params and output of `mail.message.add`, a message stored in a
//! collection.

use alloc::{string::String, vec::Vec};

/// The message to add, and where.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailMessageAddParams<'a> {
    /// The collection receiving the message.
    pub collection: String,
    /// The message bytes.
    pub message: &'a [u8],
    /// The flags the stored message starts with.
    pub flags: Vec<String>,
}

/// What the backend stored.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailMessageAddOutput {
    /// The id of the stored message, when the backend names one.
    pub id: Option<String>,
}
