//! # Message
//!
//! The message capabilities: the reading of a message, [`PimMessageGet`],
//! the submission of a message for delivery, [`PimSubmit`], its addition
//! to a mailbox, [`PimMessageAdd`], the copy, move and deletion of
//! messages, [`PimMessageCopy`], [`PimMessageMove`] and
//! [`PimMessageDelete`], which a backend serves through
//! [`PimMessageTrash`].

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

    /// Adds the copy of a message just submitted, as
    /// [`Self::message_add`] does but for an id the backend fails to look
    /// up once the message is added, left unknown.
    async fn message_file(
        &mut self,
        io: Io<V>,
        mailbox: &str,
        message: &[u8],
        flags: &[PimFlag],
    ) -> Result<Option<String>> {
        self.message_add(io, mailbox, message, flags).await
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
/// [`PimMessageDelete`] by, beside its [`PimMessageMove`]; each method
/// unsupported by default, as the deletion it serves.
#[allow(async_fn_in_trait)]
pub trait PimMessageTrash<V>: PimMessageMove<V> {
    /// The id of the mailbox marked as the trash, `None` without one.
    async fn mailbox_trash(&mut self, _io: Io<V>) -> Result<Option<String>> {
        Err(PimError::new(PimErrorCode::Unsupported, "message delete"))
    }

    /// The id of the mailbox a name, an id or a role stands for.
    async fn mailbox_resolve(&mut self, _io: Io<V>, _mailbox: &str) -> Result<String> {
        Err(PimError::new(PimErrorCode::Unsupported, "message delete"))
    }

    /// Removes the messages of `ids` from the mailbox of id `mailbox`.
    async fn message_expunge(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _ids: &[&str],
    ) -> Result<PimMessagesDeleted> {
        Err(PimError::new(PimErrorCode::Unsupported, "message delete"))
    }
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

#[cfg(test)]
mod tests {
    use core::{
        future::Future,
        pin::pin,
        task::{Context, Poll, Waker},
    };

    use alloc::{
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };

    use io_free::{io::Io, vocab};

    use crate::mail::{message::*, search::PimSearchMatch};

    vocab! {
        Hand, HandYield, HandOutput {
            Match(PimSearchMatch),
        }
    }

    const IO: Io<Hand> = Io::new();

    /// A backend whose trash, mailboxes and messages are given, telling
    /// each write it was asked.
    struct Trash {
        trash: Option<&'static str>,
        writes: Vec<String>,
    }

    impl PimMessageMove<Hand> for Trash {
        async fn message_move(
            &mut self,
            _io: Io<Hand>,
            from: &str,
            to: &str,
            ids: &[&str],
        ) -> Result<PimMessagesDone> {
            self.writes.push(format!("move {from} {to}"));
            Ok(pim_messages_found(ids, |id| id != "9"))
        }
    }

    impl PimMessageTrash<Hand> for Trash {
        async fn mailbox_trash(&mut self, _io: Io<Hand>) -> Result<Option<String>> {
            Ok(self.trash.map(String::from))
        }

        async fn mailbox_resolve(&mut self, _io: Io<Hand>, mailbox: &str) -> Result<String> {
            Ok(match mailbox {
                "trash" | "Bin" => String::from("bin-id"),
                mailbox => format!("{mailbox}-id"),
            })
        }

        async fn message_expunge(
            &mut self,
            _io: Io<Hand>,
            mailbox: &str,
            ids: &[&str],
        ) -> Result<PimMessagesDeleted> {
            self.writes.push(format!("expunge {mailbox}"));
            let count = ids.len();
            let (deletion, errors) = (PimDeletion::Flagged, Vec::new());
            Ok(PimMessagesDeleted {
                deletion,
                count,
                errors,
            })
        }
    }

    /// Runs a coroutine asking nothing of the host.
    fn run<F: Future>(future: F) -> F::Output {
        let mut cx = Context::from_waker(Waker::noop());
        match pin!(future).poll(&mut cx) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the backend asked the host"),
        }
    }

    fn delete(
        trash: Option<&'static str>,
        given: Option<&str>,
        mailbox: &str,
    ) -> (Option<(PimDeletion, usize, usize)>, Vec<String>) {
        let mut backend = Trash {
            trash,
            writes: Vec::new(),
        };
        let deleted = run(backend.message_delete(IO, mailbox, &["1", "9"], given));
        let deleted = deleted.unwrap();
        let deleted = deleted.map(|d| (d.deletion, d.count, d.errors.len()));
        (deleted, backend.writes)
    }

    #[test]
    fn a_deletion_without_a_trash_writes_nothing() {
        assert_eq!((None, vec![]), delete(None, None, "INBOX"));
    }

    #[test]
    fn a_deletion_moves_to_the_trash_given_else_the_one_marked() {
        let moved = Some((PimDeletion::Trashed, 1, 1));
        let given = delete(None, Some("Bin"), "INBOX");
        assert_eq!((moved, vec![String::from("move INBOX-id bin-id")]), given);
        let marked = delete(Some("marked"), None, "INBOX");
        assert_eq!(
            (moved, vec![String::from("move INBOX-id marked-id")]),
            marked
        );
    }

    /// The trash given by role or name resolves to the mailbox itself.
    #[test]
    fn a_deletion_in_the_trash_expunges() {
        let expunged = Some((PimDeletion::Flagged, 2, 0));
        let deleted = delete(None, Some("trash"), "Bin");
        assert_eq!((expunged, vec![String::from("expunge bin-id")]), deleted);
    }

    #[test]
    fn a_write_reaches_the_ids_found_and_misses_the_others_in_order() {
        let done = pim_messages_found(&["1", "2", "3", "2"], |id| id == "2");
        assert_eq!(2, done.count);
        let errors = Vec::from_iter(done.errors.iter().map(|(id, err)| {
            let id = id.as_deref().unwrap_or_default().to_string();
            (id, err.code.name(), err.text.clone())
        }));
        let missing = |id: &str| {
            let text = String::from("Message not found in the mailbox");
            (id.to_string(), "message-not-found", text)
        };
        assert_eq!(vec![missing("1"), missing("3")], errors);
    }
}
