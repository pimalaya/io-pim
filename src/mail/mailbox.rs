//! # Mailbox
//!
//! The mailbox capabilities: the listing, [`PimMailboxList`], with the
//! mailbox it lists and its special-use role, and the writes,
//! [`PimMailboxCreate`], [`PimMailboxRename`] and [`PimMailboxDelete`].

use alloc::{format, string::String, vec::Vec};

use io_free::io::Io;

use crate::error::{PimError, PimErrorCode, Result};

/// Each role and its lowercase wire spelling, `spam` a second one of junk.
const ROLES: [(PimMailboxRole, &str); 11] = [
    (PimMailboxRole::Inbox, "inbox"),
    (PimMailboxRole::All, "all"),
    (PimMailboxRole::Archive, "archive"),
    (PimMailboxRole::Drafts, "drafts"),
    (PimMailboxRole::Flagged, "flagged"),
    (PimMailboxRole::Important, "important"),
    (PimMailboxRole::Junk, "junk"),
    (PimMailboxRole::Junk, "spam"),
    (PimMailboxRole::Sent, "sent"),
    (PimMailboxRole::Subscribed, "subscribed"),
    (PimMailboxRole::Trash, "trash"),
];

/// The mailboxes of an account, unsupported by default. The counts are
/// asked with `counts`, a backend without them ignoring it.
#[allow(async_fn_in_trait)]
pub trait PimMailboxList<V> {
    /// Lists the mailboxes.
    async fn mailbox_list(&mut self, _io: Io<V>, _counts: bool) -> Result<PimMailboxes> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox list"))
    }
}

/// The creation of `name`, one level of the hierarchy, at the top or under
/// `parent` (a name, an id or a role, as the backend reads it),
/// unsupported by default: its id, when the backend names it, and its
/// full name.
#[allow(async_fn_in_trait)]
pub trait PimMailboxCreate<V> {
    /// Creates a mailbox.
    async fn mailbox_create(
        &mut self,
        _io: Io<V>,
        _name: &str,
        _parent: Option<&str>,
    ) -> Result<(Option<String>, String)> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox create"))
    }
}

/// The renaming of the last level of a mailbox to `name`, its parent kept,
/// unsupported by default: its id once renamed, when the backend names
/// it, and its full name.
#[allow(async_fn_in_trait)]
pub trait PimMailboxRename<V> {
    /// Renames a mailbox.
    async fn mailbox_rename(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _name: &str,
    ) -> Result<(Option<String>, String)> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox rename"))
    }
}

/// The deletion of a mailbox and the messages it holds, unsupported by
/// default: the id of the mailbox deleted.
#[allow(async_fn_in_trait)]
pub trait PimMailboxDelete<V> {
    /// Deletes a mailbox.
    async fn mailbox_delete(&mut self, _io: Io<V>, _mailbox: &str) -> Result<String> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox delete"))
    }
}

/// A listing: the mailboxes, and the error of each one that could not be
/// read, by id (`None` when the backend could not name it).
pub struct PimMailboxes {
    /// The mailboxes read.
    pub mailboxes: Vec<PimMailbox>,
    /// The error of each mailbox that could not be read.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// A mailbox, the same whatever the backend; counts are `None` when the
/// backend does not give them.
pub struct PimMailbox {
    /// The id the backend names it by.
    pub id: String,
    /// The name it shows.
    pub name: String,
    /// Its special-use role.
    pub role: Option<PimMailboxRole>,
    /// How many messages it holds.
    pub total: Option<u64>,
    /// How many of them are unread.
    pub unread: Option<u64>,
}

/// The special-use role of a mailbox.
///
/// Refs: <https://datatracker.ietf.org/doc/html/rfc6154#section-2>
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PimMailboxRole {
    /// The inbox.
    Inbox,
    /// Every message.
    All,
    /// The archive.
    Archive,
    /// The drafts.
    Drafts,
    /// The flagged messages.
    Flagged,
    /// The important messages.
    Important,
    /// The junk.
    Junk,
    /// The sent messages.
    Sent,
    /// The subscribed mailboxes.
    Subscribed,
    /// The trash.
    Trash,
}

impl PimMailboxRole {
    /// Reads a role off its wire spelling, one leading `\` stripped and
    /// case insensitive, `None` for one no registry knows.
    pub fn known(raw: &str) -> Option<Self> {
        let raw = raw.trim_start_matches('\\').to_ascii_lowercase();
        ROLES
            .iter()
            .find(|(_, name)| *name == raw)
            .map(|(role, _)| *role)
    }

    /// The lowercase wire spelling.
    pub fn name(self) -> &'static str {
        ROLES
            .iter()
            .find(|(role, _)| *role == self)
            .map_or("", |r| r.1)
    }
}

/// Refuses a mailbox name holding `delimiter`, the hierarchy separator of
/// the backend, the name being one level of the hierarchy.
pub fn pim_mailbox_level(name: &str, delimiter: char) -> Result<()> {
    if !name.contains(delimiter) {
        return Ok(());
    }

    let text = format!(
        "Mailbox name `{name}` must not hold `{delimiter}`, the hierarchy delimiter: it names \
        one level of the hierarchy"
    );
    Err(PimError::new(PimErrorCode::Backend, text))
}
