//! # Message
//!
//! The message capabilities: the reading of a message, [`PimMessageGet`],
//! the submission of a message for delivery, [`PimSubmit`], its addition
//! to a mailbox, [`PimMessageAdd`], the copy, move and deletion of
//! messages, [`PimMessageCopy`], [`PimMessageMove`] and
//! [`PimMessageDelete`], which a backend serves through
//! [`PimMessageTrash`]; [`pim_file`] files the copy of a message once
//! submitted.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::flag::PimFlag,
};

/// The reading of the message `id` of a mailbox (a name, an id or a role,
/// as the backend reads it), unsupported by default; with `seen`, the
/// message is marked seen, as its flags then tell.
#[allow(async_fn_in_trait)]
pub trait PimMessageGet<V> {
    /// Reads a message.
    async fn message_get(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _id: &str,
        _seen: bool,
    ) -> Result<PimMessage> {
        Err(PimError::new(PimErrorCode::Unsupported, "message get"))
    }
}

/// A message read: its RFC 5322 bytes and its flags.
pub struct PimMessage {
    /// The RFC 5322 bytes.
    pub raw: Vec<u8>,
    /// The flags, in the order of [`crate::mail::flag::pim_flags`].
    pub flags: Vec<PimFlag>,
}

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

/// The copy of the messages of `ids` from the mailbox `from` to the mailbox
/// `to` (each a name, an id or a role, as the backend reads it),
/// unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimMessageCopy<V> {
    /// Copies messages.
    async fn message_copy(
        &mut self,
        _io: Io<V>,
        _from: &str,
        _to: &str,
        _ids: &[&str],
    ) -> Result<PimMessagesDone> {
        Err(PimError::new(PimErrorCode::Unsupported, "message copy"))
    }
}

/// The move of the messages of `ids` from the mailbox `from` to the mailbox
/// `to`, unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimMessageMove<V> {
    /// Moves messages.
    async fn message_move(
        &mut self,
        _io: Io<V>,
        _from: &str,
        _to: &str,
        _ids: &[&str],
    ) -> Result<PimMessagesDone> {
        Err(PimError::new(PimErrorCode::Unsupported, "message move"))
    }
}

/// The deletion of the messages of `ids` from a mailbox, trash first: moved
/// to `trash`, else to the mailbox the backend marks as the trash, or
/// removed when already there; unsupported by default. `None` when no
/// trash is given nor marked.
#[allow(async_fn_in_trait)]
pub trait PimMessageDelete<V> {
    /// Deletes messages.
    async fn message_delete(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _ids: &[&str],
        _trash: Option<&str>,
    ) -> Result<Option<PimMessagesDeleted>> {
        Err(PimError::new(PimErrorCode::Unsupported, "message delete"))
    }
}

/// What a backend deleting messages trash first serves
/// [`PimMessageDelete`] by, beside its [`PimMessageMove`].
#[allow(async_fn_in_trait)]
pub trait PimMessageTrash<V>: PimMessageMove<V> {
    /// The id of the mailbox marked as the trash, `None` without one.
    async fn mailbox_trash(&mut self, io: Io<V>) -> Result<Option<String>>;

    /// The id of the mailbox a name, an id or a role stands for.
    async fn mailbox_resolve(&mut self, io: Io<V>, mailbox: &str) -> Result<String>;

    /// Removes the messages of `ids` from the mailbox of id `mailbox`.
    async fn message_expunge(
        &mut self,
        io: Io<V>,
        mailbox: &str,
        ids: &[&str],
    ) -> Result<PimMessagesDeleted>;
}

impl<V, T: PimMessageTrash<V>> PimMessageDelete<V> for T {
    async fn message_delete(
        &mut self,
        io: Io<V>,
        mailbox: &str,
        ids: &[&str],
        trash: Option<&str>,
    ) -> Result<Option<PimMessagesDeleted>> {
        let trash = match trash {
            Some(trash) => trash.to_string(),
            None => match self.mailbox_trash(io).await? {
                Some(trash) => trash,
                None => return Ok(None),
            },
        };

        let mailbox = self.mailbox_resolve(io, mailbox).await?;
        let trash = self.mailbox_resolve(io, &trash).await?;
        if mailbox == trash {
            return self.message_expunge(io, &mailbox, ids).await.map(Some);
        }

        let moved = self.message_move(io, &mailbox, &trash, ids).await?;
        Ok(Some(PimMessagesDeleted {
            deletion: PimDeletion::Trashed,
            count: moved.count,
            errors: moved.errors,
        }))
    }
}

/// A write on messages: how many it reached, and the error of each one it
/// did not, by id (`None` when the backend could not name it).
pub struct PimMessagesDone {
    /// The number of messages reached.
    pub count: usize,
    /// The error of each message not reached.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// A deletion: what became of the messages, how many it reached, and the
/// error of each one it did not.
pub struct PimMessagesDeleted {
    /// What became of the messages.
    pub deletion: PimDeletion,
    /// The number of messages reached.
    pub count: usize,
    /// The error of each message not reached.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// What a deletion did to the messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PimDeletion {
    /// Moved to the trash.
    Trashed,
    /// Removed from the trash for good.
    Removed,
    /// Flagged `\Deleted` in the trash, an expunge still owing.
    Flagged,
}

/// The write on the messages of `ids` reaching those `found` tells, each
/// other one an item error of [`pim_message_missing`].
pub fn pim_messages_found(ids: &[&str], found: impl Fn(&str) -> bool) -> PimMessagesDone {
    let mut done = PimMessagesDone {
        count: 0,
        errors: Vec::new(),
    };

    for id in ids {
        match found(id) {
            true => done.count += 1,
            false => done.errors.push(pim_message_missing(id)),
        }
    }

    done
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
