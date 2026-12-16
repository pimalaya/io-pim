//! # Envelope
//!
//! The envelope listing capability, [`PimEnvelopeList`], and the message
//! summary it lists.

use alloc::{string::String, vec::Vec};

use chrono::{DateTime, FixedOffset};
use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::flag::PimFlag,
};

/// The envelopes of a mailbox, most recent first, unsupported by default:
/// page `page`, from 1, of `size` envelopes, every one without a size.
/// The mailbox is a name, an id or a role, as the backend reads it. With
/// `attachment`, each tells whether its message holds an attachment; a
/// backend telling it anyway ignores it.
#[allow(async_fn_in_trait)]
pub trait PimEnvelopeList<V> {
    /// Lists a page of envelopes.
    async fn envelope_list(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _page: u32,
        _size: Option<u32>,
        _attachment: bool,
    ) -> Result<PimEnvelopes> {
        Err(PimError::new(PimErrorCode::Unsupported, "envelope list"))
    }
}

/// A page of envelopes, whether a page follows, how many messages the
/// mailbox holds when the backend counts them, and the error of each
/// message that could not be read, by id when known.
pub struct PimEnvelopes {
    /// The envelopes of the page.
    pub envelopes: Vec<PimEnvelope>,
    /// Whether a page follows.
    pub more: bool,
    /// How many messages the mailbox holds.
    pub total: Option<u64>,
    /// The error of each message that could not be read.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// A message summary, enough to list it without its body.
#[derive(Default)]
pub struct PimEnvelope {
    /// The id the backend names the message by.
    pub id: String,
    /// The bare `Message-ID`.
    pub message_id: Option<String>,
    /// The bare ids of `In-Reply-To`.
    pub in_reply_to: Vec<String>,
    /// The flags, as [`pim_flags`](crate::mail::flag::pim_flags) keeps
    /// them.
    pub flags: Vec<PimFlag>,
    /// The decoded subject.
    pub subject: Option<String>,
    /// The senders.
    pub from: Vec<PimAddress>,
    /// The recipients.
    pub to: Vec<PimAddress>,
    /// The date the message was sent.
    pub date: Option<DateTime<FixedOffset>>,
    /// The size of the message, in octets.
    pub size: Option<u64>,
    /// Whether the message holds an attachment.
    pub has_attachment: Option<bool>,
}

/// An address and its display name.
pub struct PimAddress {
    /// The decoded display name.
    pub name: Option<String>,
    /// The address.
    pub email: String,
}
