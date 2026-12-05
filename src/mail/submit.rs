//! # Submit
//!
//! The `mail.submit` request: a message handed to a backend for
//! delivery.

use alloc::{string::String, vec::Vec};

use io_free::vocab::Request;

use crate::{binding::PimLayer, error::PimError};

/// Submits a message for delivery (pimdir capability `mail.submit`).
pub enum PimMailSubmit {}

impl Request for PimMailSubmit {
    type Ask = PimMailSubmitParams;
    type Reply<'a> = Result<PimMailSubmitOutput, PimError>;
}

/// The message to submit and its envelope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PimMailSubmitParams {
    /// The envelope sender.
    pub from: String,
    /// The envelope recipients.
    pub rcpts: Vec<String>,
    /// The message bytes, its `Bcc` field kept: the backend removes it.
    pub message: Vec<u8>,
    /// The collection a copy of the sent message belongs in, if any.
    pub copy: Option<String>,
}

/// What a backend did beyond delivering the message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PimMailSubmitOutput {
    /// Whether the backend filed the copy itself (pimdir capability
    /// `mail.submit.copy`).
    pub copied: bool,
}

/// A layer serving [`PimMailSubmit`] over the transport vocabulary `V`.
pub type PimMailSubmitLayer<V> = PimLayer<V, PimMailSubmitParams, PimMailSubmitOutput>;
