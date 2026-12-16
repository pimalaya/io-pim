//! # Message
//!
//! The message capabilities: the submission of a message for delivery,
//! [`PimSubmit`], and its addition to a mailbox, [`PimMessageAdd`];
//! [`pim_file`] files the copy of a message once submitted.

use alloc::string::{String, ToString};

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::flag::PimFlag,
};

/// The submission of a message for delivery, unsupported by default, its
/// envelope read off its header as the protocol needs it, its `Bcc:`
/// field kept from the recipients.
#[allow(async_fn_in_trait)]
pub trait PimSubmit<V> {
    /// Submits a message.
    async fn submit(&mut self, _io: Io<V>, _message: &[u8]) -> Result<()> {
        Err(PimError::new(PimErrorCode::Unsupported, "submit"))
    }
}

/// The addition of a message to a mailbox (a name, an id or a role, as
/// the backend reads it) with `flags`, unsupported by default: the id it
/// got, when the backend names it.
#[allow(async_fn_in_trait)]
pub trait PimMessageAdd<V> {
    /// Adds a message.
    async fn message_add(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _message: &[u8],
        _flags: &[PimFlag],
    ) -> Result<Option<String>> {
        Err(PimError::new(PimErrorCode::Unsupported, "message add"))
    }
}

/// The item error of the message `id` the mailbox does not hold.
pub fn pim_message_missing(id: &str) -> (Option<String>, PimError) {
    let text = "Message not found in the mailbox";
    let err = PimError::new(PimErrorCode::MessageNotFound, text);
    (Some(id.to_string()), err)
}

/// What became of a message sent and the copy asked of it.
pub enum PimSent {
    /// Sent, no copy asked.
    Sent,
    /// Sent, its copy filed under the id the backend named, if any.
    Filed(Option<String>),
    /// Sent, but filing its copy failed: never to be sent again.
    Unfiled(PimError),
}

/// Adds the copy of a message once submitted, with `flags`, to the
/// mailbox of `copy`; a failure never fails the send. Apart from the
/// submission, so that one backend may both submit and file.
pub async fn pim_file<V, S: PimMessageAdd<V>>(
    io: Io<V>,
    copy: Option<(&mut S, &str)>,
    message: &[u8],
    flags: &[PimFlag],
) -> PimSent {
    let Some((storage, mailbox)) = copy else {
        return PimSent::Sent;
    };

    match storage.message_add(io, mailbox, message, flags).await {
        Ok(id) => PimSent::Filed(id),
        Err(err) => PimSent::Unfiled(err),
    }
}
