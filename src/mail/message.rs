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
    session::PimBackend,
};

pim_capability! {
    /// The reading of a message, unsupported by default.
    PimMessageGet, PimMessageGetLocal {
        /// Reads a message.
        fn message_get(PimMessageGetParams<'_>) -> PimMessage = "message get";
    }
}

/// What a reading asks: the message `id` of `mailbox`.
#[derive(Clone, Copy, Debug)]
pub struct PimMessageGetParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The id of the message.
    pub id: &'a str,
    /// Whether the message is marked seen, as its flags then tell.
    pub seen: bool,
}

/// A message read: its RFC 5322 bytes and its flags.
pub struct PimMessage {
    /// The RFC 5322 bytes.
    pub raw: Vec<u8>,
    /// The flags, in the order of [`crate::mail::flag::pim_flags`].
    pub flags: Vec<PimFlag>,
}

pim_capability! {
    /// The submission of a message for delivery, unsupported by default, its
    /// envelope read off its header as the protocol needs it, its `Bcc:`
    /// field kept from the recipients.
    PimSubmit, PimSubmitLocal {
        /// Submits a message.
        fn submit(PimSubmitParams<'_>) -> PimSubmitOutput = "submit";
    }
}

/// What a submission asks.
#[derive(Clone, Copy, Debug)]
pub struct PimSubmitParams<'a> {
    /// The RFC 5322 bytes, lent.
    pub message: &'a [u8],
}

/// What a submission tells the filing of its copy, opaque to the caller:
/// the id the backend gave the message sent, when it names one.
#[derive(Clone, Debug, Default)]
pub struct PimSubmitOutput {
    /// The id of the message sent.
    pub id: Option<String>,
}

/// The addition of a message to a mailbox, unsupported by default.
///
/// Its futures are `Send`; [`PimMessageAddLocal`] is the variant for a
/// backend whose are not, which every implementer of this one gets.
pub trait PimMessageAdd<V>: PimBackend<Session: Send> + Send + Sync {
    /// Adds a message.
    fn message_add(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMessageAddParams<'_>,
    ) -> impl Future<Output = Result<PimMessageAdded>> + Send {
        async { Err(PimError::new(PimErrorCode::Unsupported, "message add")) }
    }

    /// Adds the copy of a message just submitted, as
    /// [`Self::message_add`] does but for an id the backend fails to look
    /// up once the message is added, left unknown.
    fn message_file(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimMessageFileParams<'_>,
    ) -> impl Future<Output = Result<PimMessageAdded>> + Send {
        PimMessageAdd::message_add(self, io, session, &params.add)
    }
}

/// [`PimMessageAdd`] for a backend whose futures are not `Send`, run by
/// blocking hosts only.
#[allow(async_fn_in_trait)]
pub trait PimMessageAddLocal<V>: PimBackend {
    /// Adds a message.
    async fn message_add(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMessageAddParams<'_>,
    ) -> Result<PimMessageAdded> {
        Err(PimError::new(PimErrorCode::Unsupported, "message add"))
    }

    /// Adds the copy of a message just submitted, as
    /// [`PimMessageAdd::message_file`] does.
    async fn message_file(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimMessageFileParams<'_>,
    ) -> Result<PimMessageAdded> {
        PimMessageAddLocal::message_add(self, io, session, &params.add).await
    }
}

impl<V, T: PimMessageAdd<V>> PimMessageAddLocal<V> for T {
    async fn message_add(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimMessageAddParams<'_>,
    ) -> Result<PimMessageAdded> {
        PimMessageAdd::message_add(self, io, session, params).await
    }

    async fn message_file(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimMessageFileParams<'_>,
    ) -> Result<PimMessageAdded> {
        PimMessageAdd::message_file(self, io, session, params).await
    }
}

/// What an addition asks.
#[derive(Clone, Copy, Debug)]
pub struct PimMessageAddParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The RFC 5322 bytes, lent.
    pub message: &'a [u8],
    /// The flags the message gets.
    pub flags: &'a [PimFlag],
}

/// What the filing of a sent copy asks: the addition, and what the
/// submission told.
#[derive(Clone, Copy, Debug)]
pub struct PimMessageFileParams<'a> {
    /// The addition.
    pub add: PimMessageAddParams<'a>,
    /// What the submission of the message told.
    pub sent: &'a PimSubmitOutput,
}

/// A message added: the id it got, when the backend names it.
#[derive(Clone, Debug, Default)]
pub struct PimMessageAdded {
    /// The id of the message added.
    pub id: Option<String>,
}

pim_capability! {
    /// The copy of messages from one mailbox to another, unsupported by
    /// default.
    PimMessageCopy, PimMessageCopyLocal {
        /// Copies messages.
        fn message_copy(PimMessageCopyParams<'_>) -> PimMessagesDone = "message copy";
    }
}

pim_capability! {
    /// The move of messages from one mailbox to another, unsupported by
    /// default.
    PimMessageMove, PimMessageMoveLocal {
        /// Moves messages.
        fn message_move(PimMessageCopyParams<'_>) -> PimMessagesDone = "message move";
    }
}

/// What a copy or a move asks: the messages of `ids` from the mailbox
/// `from` to the mailbox `to`.
#[derive(Clone, Copy, Debug)]
pub struct PimMessageCopyParams<'a> {
    /// The mailbox the messages are in: a name, an id or a role, as the
    /// backend reads it.
    pub from: &'a str,
    /// The mailbox the messages go to, read the same way.
    pub to: &'a str,
    /// The ids of the messages.
    pub ids: &'a [&'a str],
}

pim_capability! {
    /// The deletion of messages, trash first, unsupported by default: `None`
    /// when no trash is given nor marked.
    PimMessageDelete, PimMessageDeleteLocal {
        /// Deletes messages.
        fn message_delete(PimMessageDeleteParams<'_>) -> Option<PimMessagesDeleted> = "message delete";
    }
}

/// What a deletion asks: the messages of `ids` of `mailbox` moved to
/// `trash`, else to the mailbox the backend marks as the trash, or removed
/// when already there.
#[derive(Clone, Copy, Debug)]
pub struct PimMessageDeleteParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The ids of the messages.
    pub ids: &'a [&'a str],
    /// The trash, read the same way; `None` for the one the backend marks.
    pub trash: Option<&'a str>,
}

/// What a backend deleting messages trash first serves
/// [`PimMessageDelete`] by, beside its [`PimMessageMove`]; each method
/// unsupported by default, as the deletion it serves.
pub trait PimMessageTrash<V>: PimMessageMove<V> {
    /// The id of the mailbox marked as the trash, as
    /// [`Self::mailbox_resolve`] would give it, `None` without one.
    fn mailbox_trash(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
    ) -> impl Future<Output = Result<Option<String>>> + Send {
        async { Err(PimError::new(PimErrorCode::Unsupported, "message delete")) }
    }

    /// The id of the mailbox a name, an id or a role stands for.
    fn mailbox_resolve(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _mailbox: &str,
    ) -> impl Future<Output = Result<String>> + Send {
        async { Err(PimError::new(PimErrorCode::Unsupported, "message delete")) }
    }

    /// Removes the messages of `ids` from the mailbox of id `mailbox`.
    fn message_expunge(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _mailbox: &str,
        _ids: &[&str],
    ) -> impl Future<Output = Result<PimMessagesDeleted>> + Send {
        async { Err(PimError::new(PimErrorCode::Unsupported, "message delete")) }
    }
}

impl<V, T: PimMessageTrash<V>> PimMessageDelete<V> for T {
    async fn message_delete(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimMessageDeleteParams<'_>,
    ) -> Result<Option<PimMessagesDeleted>> {
        let PimMessageDeleteParams {
            mailbox,
            ids,
            trash,
        } = *params;
        let (trash, resolved) = match trash {
            Some(trash) => (trash.to_string(), false),
            None => match self.mailbox_trash(io, session).await? {
                Some(trash) => (trash, true),
                None => return Ok(None),
            },
        };

        let mailbox = self.mailbox_resolve(io, session, mailbox).await?;
        let trash = match resolved {
            true => trash,
            false => self.mailbox_resolve(io, session, &trash).await?,
        };
        if mailbox == trash {
            return self
                .message_expunge(io, session, &mailbox, ids)
                .await
                .map(Some);
        }

        let moved = PimMessageCopyParams {
            from: &mailbox,
            to: &trash,
            ids,
        };
        let moved = PimMessageMove::message_move(self, io, session, &moved).await?;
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
    use io_process::ProcessExec;

    use crate::{
        mail::message::*,
        session::{PimBackend, PimSession},
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Exec(ProcessExec),
        }
    }

    const IO: Io<Hand> = Io::new();

    /// A backend whose trash is given, its session the writes it was
    /// asked, and the names it resolved.
    struct Trash {
        trash: Option<&'static str>,
    }

    impl PimBackend for Trash {
        type Session = Writes;
    }

    /// The writes a backend was asked, and the names it resolved.
    #[derive(Default)]
    struct Writes(Vec<String>);

    impl PimSession for Writes {}

    impl PimMessageMove<Hand> for Trash {
        async fn message_move(
            &self,
            _io: Io<Hand>,
            session: &mut Self::Session,
            params: &PimMessageCopyParams<'_>,
        ) -> Result<PimMessagesDone> {
            let PimMessageCopyParams { from, to, ids } = *params;
            session.0.push(format!("move {from} {to}"));
            Ok(pim_messages_found(ids, |id| id != "9"))
        }
    }

    impl PimMessageTrash<Hand> for Trash {
        async fn mailbox_trash(
            &self,
            _io: Io<Hand>,
            _session: &mut Self::Session,
        ) -> Result<Option<String>> {
            Ok(self.trash.map(String::from))
        }

        async fn mailbox_resolve(
            &self,
            _io: Io<Hand>,
            session: &mut Self::Session,
            mailbox: &str,
        ) -> Result<String> {
            session.0.push(format!("resolve {mailbox}"));
            Ok(match mailbox {
                "trash" | "Bin" => String::from("bin-id"),
                mailbox => format!("{mailbox}-id"),
            })
        }

        async fn message_expunge(
            &self,
            _io: Io<Hand>,
            session: &mut Self::Session,
            mailbox: &str,
            ids: &[&str],
        ) -> Result<PimMessagesDeleted> {
            session.0.push(format!("expunge {mailbox}"));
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
        let backend = Trash { trash };
        let mut writes = Writes::default();
        let ids = ["1", "9"];
        let params = PimMessageDeleteParams {
            mailbox,
            ids: &ids,
            trash: given,
        };
        let deleted = PimMessageDelete::message_delete(&backend, IO, &mut writes, &params);
        let deleted = run(deleted);
        let deleted = deleted.unwrap();
        let deleted = deleted.map(|d| (d.deletion, d.count, d.errors.len()));
        (deleted, writes.0)
    }

    #[test]
    fn a_deletion_without_a_trash_writes_nothing() {
        assert_eq!((None, vec![]), delete(None, None, "INBOX"));
    }

    /// The trash marked is an id already, resolved no second time.
    #[test]
    fn a_deletion_moves_to_the_trash_given_else_the_one_marked() {
        let asked = |asked: &[&str]| Vec::from_iter(asked.iter().map(ToString::to_string));
        let moved = Some((PimDeletion::Trashed, 1, 1));
        let given = asked(&["resolve INBOX", "resolve Bin", "move INBOX-id bin-id"]);
        assert_eq!((moved, given), delete(None, Some("Bin"), "INBOX"));
        let marked = asked(&["resolve INBOX", "move INBOX-id marked"]);
        assert_eq!((moved, marked), delete(Some("marked"), None, "INBOX"));

        let expunged = Some((PimDeletion::Flagged, 2, 0));
        let marked = asked(&["resolve Bin", "expunge bin-id"]);
        assert_eq!((expunged, marked), delete(Some("bin-id"), None, "Bin"));
    }

    /// The trash given by role or name resolves to the mailbox itself.
    #[test]
    fn a_deletion_in_the_trash_expunges() {
        let expunged = Some((PimDeletion::Flagged, 2, 0));
        let deleted = delete(None, Some("trash"), "Bin");
        let asked = ["resolve Bin", "resolve trash", "expunge bin-id"];
        assert_eq!((expunged, asked.map(String::from).to_vec()), deleted);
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
