//! # Submit
//!
//! The params and output of `mail.submit`, a message handed to a backend
//! for delivery.

use alloc::{string::String, vec::Vec};

/// The message to submit and its envelope.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailSubmitParams<'a> {
    /// The envelope sender.
    pub from: String,
    /// The envelope recipients.
    pub rcpts: Vec<String>,
    /// The message bytes, its `Bcc` field kept: the backend removes it
    /// from what it transmits.
    pub message: &'a [u8],
    /// The collection the backend files a copy in, named only to a
    /// backend stating `mail.submit.copy`.
    pub copy: Option<String>,
}

/// What a backend did beyond delivering the message.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailSubmitOutput {
    /// The id of the copy the backend filed, when it names one.
    pub copy_id: Option<String>,
}
