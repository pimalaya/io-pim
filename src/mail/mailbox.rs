//! # Mailbox
//!
//! The mailbox capabilities: the listing, [`PimMailboxList`], with the
//! mailbox it lists and its special-use role, and the writes,
//! [`PimMailboxCreate`], [`PimMailboxRename`] and [`PimMailboxDelete`];
//! and the rules every binding resolves, names and refuses a mailbox by.

use core::error::Error;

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
#[derive(Clone, Debug, PartialEq)]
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
    /// A role no registry knows, as spelled.
    Other(String),
}

impl PimMailboxRole {
    /// Reads a role off its wire spelling, one leading `\` stripped and
    /// case insensitive, `None` for one no registry knows.
    pub fn known(raw: &str) -> Option<Self> {
        let raw = raw.trim_start_matches('\\').to_ascii_lowercase();
        ROLES
            .iter()
            .find(|(_, name)| *name == raw)
            .map(|(role, _)| role.clone())
    }

    /// Reads a role as [`Self::known`] does, one no registry knows kept as
    /// spelled.
    pub fn parse(raw: &str) -> Self {
        Self::known(raw).unwrap_or_else(|| Self::Other(raw.into()))
    }

    /// The lowercase wire spelling, a role no registry knows as spelled.
    pub fn name(&self) -> &str {
        let known = ROLES.iter().find(|(role, _)| role == self);
        match self {
            Self::Other(raw) => raw,
            _ => known.map_or("", |r| r.1),
        }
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

/// The id of the mailbox `mailbox` names among `listed`, each an id, a
/// name and a role: by id, else by name, else by role; `None` when none
/// does, refused when several carry the name or the role.
pub fn pim_mailbox_resolve<'a>(
    mailbox: &str,
    listed: impl IntoIterator<Item = (&'a str, Option<&'a str>, Option<PimMailboxRole>)>,
) -> Result<Option<String>> {
    let listed = Vec::from_iter(listed);
    if listed.iter().any(|(id, ..)| *id == mailbox) {
        return Ok(Some(String::from(mailbox)));
    }

    let known = PimMailboxRole::known(mailbox);
    let named = listed.iter().filter(|(_, name, _)| *name == Some(mailbox));
    let named = Vec::from_iter(named.map(|(id, ..)| *id));
    let roled = listed
        .iter()
        .filter(|(.., role)| known.is_some() && *role == known);
    let roled = Vec::from_iter(roled.map(|(id, ..)| *id));
    let role = known.as_ref().map_or("", PimMailboxRole::name);

    let text = match (named.as_slice(), roled.as_slice()) {
        ([id], _) | ([], [id]) => return Ok(Some(String::from(*id))),
        ([], []) => return Ok(None),
        ([], ids) => format!(
            "Several mailboxes carry the `{role}` role ({}): pass the mailbox id, or set \
            `mailbox.alias.{role}` in your configuration",
            ids.join(", "),
        ),
        (ids, _) => format!(
            "Several mailboxes are named `{mailbox}` ({}): pass the mailbox id",
            ids.join(", ")
        ),
    };
    Err(PimError::new(PimErrorCode::Backend, text))
}

/// The id of the one mailbox carrying `role` among `listed`, each an id
/// and a role: `None` when none does, refused when several do.
pub fn pim_mailbox_role<'a>(
    role: PimMailboxRole,
    listed: impl IntoIterator<Item = (&'a str, Option<PimMailboxRole>)>,
) -> Result<Option<String>> {
    let roled = listed
        .into_iter()
        .filter(|(_, other)| other.as_ref() == Some(&role));
    let ids = Vec::from_iter(roled.map(|(id, _)| id));
    match ids.as_slice() {
        [] => Ok(None),
        [id] => Ok(Some(String::from(*id))),
        ids => {
            let text = format!(
                "Several mailboxes carry the `{role}` role ({}): pass the mailbox id, or set \
                `mailbox.alias.{role}` in your configuration",
                ids.join(", "),
                role = role.name(),
            );
            Err(PimError::new(PimErrorCode::Backend, text))
        }
    }
}

/// The refusal to create `name`, a mailbox of that name existing already,
/// with the error of the backend saying so, if any, as its sources.
pub fn pim_mailbox_duplicate(name: &str, err: Option<&dyn Error>) -> PimError {
    let code = PimErrorCode::MailboxDuplicate;
    let text = format!("Cannot create mailbox `{name}`: it exists already");
    match err {
        Some(err) => PimError::wrapped(code, text, err),
        None => PimError::new(code, text),
    }
}

/// The refusal to delete `name`, a `kind`, while it holds `children`.
pub fn pim_mailbox_holds(kind: &str, name: &str, children: &[String]) -> PimError {
    let children = children.join("`, `");
    let text = format!("Cannot delete {kind} `{name}`: it holds `{children}`; delete them first");
    PimError::new(PimErrorCode::Backend, text)
}
