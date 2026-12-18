//! # Mailbox
//!
//! The mailbox capabilities: the listing, [`PimMailboxList`], with the
//! mailbox it lists and its special-use role, and the writes,
//! [`PimMailboxCreate`], [`PimMailboxRename`] and [`PimMailboxDelete`];
//! and the rules every binding resolves, names and refuses a mailbox by.

use core::error::Error;

use alloc::{format, string::String, vec::Vec};

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    session::PimBackend,
};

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

/// The mailboxes of an account, unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimMailboxList<V>: PimBackend {
    /// Lists the mailboxes.
    async fn mailbox_list(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMailboxListParams<'_>,
    ) -> Result<PimMailboxes> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox list"))
    }
}

/// What a listing asks.
#[derive(Clone, Copy, Debug)]
pub struct PimMailboxListParams<'a> {
    /// Whether each mailbox carries its counts; a backend without them
    /// ignores it.
    pub counts: bool,
    /// The aliases the backend resolves to a mailbox path of its own; a
    /// backend naming no mailbox by path ignores them.
    pub aliases: &'a [&'a str],
}

/// A listing: the mailboxes, the error of each one that could not be read,
/// by id (`None` when the backend could not name it), and the mailbox path
/// of each alias the backend resolved.
#[derive(Default)]
pub struct PimMailboxes {
    /// The mailboxes read.
    pub mailboxes: Vec<PimMailbox>,
    /// The error of each mailbox that could not be read.
    pub errors: Vec<(Option<String>, PimError)>,
    /// Each alias asked that the backend resolved, with the mailbox path it
    /// resolved it to; an alias it could not resolve is left out.
    pub aliases: Vec<(String, String)>,
}

/// The creation of a mailbox, one level of the hierarchy, unsupported by
/// default.
#[allow(async_fn_in_trait)]
pub trait PimMailboxCreate<V>: PimBackend {
    /// Creates a mailbox.
    async fn mailbox_create(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMailboxCreateParams<'_>,
    ) -> Result<PimMailboxCreated> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox create"))
    }
}

/// What a creation asks: `name` at the top or under `parent`.
#[derive(Clone, Copy, Debug)]
pub struct PimMailboxCreateParams<'a> {
    /// The name, one level of the hierarchy.
    pub name: &'a str,
    /// The parent: a name, an id or a role, as the backend reads it.
    pub parent: Option<&'a str>,
}

/// A mailbox created: its id, when the backend names it, and its full
/// name.
#[derive(Clone, Debug, Default)]
pub struct PimMailboxCreated {
    /// The id of the mailbox created.
    pub id: Option<String>,
    /// Its full name.
    pub name: String,
}

/// The renaming of the last level of a mailbox, its parent kept,
/// unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimMailboxRename<V>: PimBackend {
    /// Renames a mailbox.
    async fn mailbox_rename(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMailboxRenameParams<'_>,
    ) -> Result<PimMailboxRenamed> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox rename"))
    }
}

/// What a renaming asks: the last level of `mailbox` renamed to `name`.
#[derive(Clone, Copy, Debug)]
pub struct PimMailboxRenameParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The new name of its last level.
    pub name: &'a str,
}

/// A mailbox renamed: its id once renamed, when the backend names it, and
/// its full name.
#[derive(Clone, Debug, Default)]
pub struct PimMailboxRenamed {
    /// The id of the mailbox once renamed.
    pub id: Option<String>,
    /// Its full name.
    pub name: String,
}

/// The deletion of a mailbox and the messages it holds, unsupported by
/// default.
#[allow(async_fn_in_trait)]
pub trait PimMailboxDelete<V>: PimBackend {
    /// Deletes a mailbox.
    async fn mailbox_delete(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimMailboxDeleteParams<'_>,
    ) -> Result<PimMailboxDeleted> {
        Err(PimError::new(PimErrorCode::Unsupported, "mailbox delete"))
    }
}

/// What a deletion asks.
#[derive(Clone, Copy, Debug)]
pub struct PimMailboxDeleteParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
}

/// A mailbox deleted.
#[derive(Clone, Debug, Default)]
pub struct PimMailboxDeleted {
    /// The id of the mailbox deleted.
    pub id: String,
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

#[cfg(test)]
mod tests {
    use alloc::{
        string::{String, ToString},
        vec,
    };

    use crate::{error::PimError, mail::mailbox::*};

    #[test]
    fn a_role_reads_off_its_wire_spelling() {
        assert_eq!(Some(PimMailboxRole::Junk), PimMailboxRole::known("\\Junk"));
        assert_eq!(Some(PimMailboxRole::Junk), PimMailboxRole::known("SPAM"));
        assert_eq!(Some(PimMailboxRole::Sent), PimMailboxRole::known("Sent"));
        assert_eq!(None, PimMailboxRole::known("Work"));
        assert_eq!("junk", PimMailboxRole::Junk.name());

        let other = PimMailboxRole::parse("X-Custom");
        assert_eq!(PimMailboxRole::Other("X-Custom".into()), other);
        assert_eq!("X-Custom", other.name());
    }

    fn listed() -> [(&'static str, Option<&'static str>, Option<PimMailboxRole>); 5] {
        [
            ("1", Some("INBOX"), Some(PimMailboxRole::Inbox)),
            ("2", Some("Archive"), None),
            ("3", Some("Corbeille"), Some(PimMailboxRole::Trash)),
            ("4", Some("Sent"), None),
            ("5", Some("Envoyés"), Some(PimMailboxRole::Sent)),
        ]
    }

    fn resolve(mailbox: &str) -> Result<Option<String>> {
        pim_mailbox_resolve(mailbox, listed())
    }

    /// An id first, then a name, then a role: a folder named `Sent` wins
    /// over the one carrying the sent role.
    #[test]
    fn a_mailbox_resolves_by_id_then_name_then_role() {
        assert_eq!(Some("3".to_string()), resolve("3").unwrap());
        assert_eq!(Some("2".to_string()), resolve("Archive").unwrap());
        assert_eq!(Some("3".to_string()), resolve("trash").unwrap());
        assert_eq!(Some("4".to_string()), resolve("Sent").unwrap());
        assert_eq!(Some("5".to_string()), resolve("sent").unwrap());
        assert_eq!(None, resolve("Drafts").unwrap());
        assert_eq!(None, resolve("archive").unwrap());
    }

    #[test]
    fn several_mailboxes_of_a_name_or_a_role_are_refused() {
        let names = [("a", Some("Work"), None), ("b", Some("Work"), None)];
        let err = pim_mailbox_resolve("Work", names).unwrap_err();
        assert_eq!("backend", err.code.name());
        assert_eq!(
            "Several mailboxes are named `Work` (a, b): pass the mailbox id",
            err.text
        );

        let trash = Some(PimMailboxRole::Trash);
        let roles = [("a", Some("Bin"), trash.clone()), ("b", Some("Old"), trash)];
        let err = pim_mailbox_resolve("\\Trash", roles.clone()).unwrap_err();
        let text = "Several mailboxes carry the `trash` role (a, b): pass the mailbox id, or \
            set `mailbox.alias.trash` in your configuration";
        assert_eq!(text, err.text);

        let roles = roles.map(|(id, _, role)| (id, role));
        let err = pim_mailbox_role(PimMailboxRole::Trash, roles).unwrap_err();
        assert_eq!(text, err.text);
    }

    #[test]
    fn the_one_mailbox_of_a_role_or_none() {
        let listed = listed().map(|(id, _, role)| (id, role));
        let trash = pim_mailbox_role(PimMailboxRole::Trash, listed.clone());
        assert_eq!(Some("3".to_string()), trash.unwrap());
        let drafts = pim_mailbox_role(PimMailboxRole::Drafts, listed);
        assert_eq!(None, drafts.unwrap());
    }

    #[test]
    fn the_refusals_of_a_level_a_duplicate_and_a_parent() {
        assert!(pim_mailbox_level("a.b", '/').is_ok());
        let err = pim_mailbox_level("a/b", '/').unwrap_err();
        assert_eq!("backend", err.code.name());
        let text = "Mailbox name `a/b` must not hold `/`, the hierarchy delimiter: it names \
            one level of the hierarchy";
        assert_eq!(text, err.text);

        let err = pim_mailbox_duplicate("Work", None);
        assert_eq!("mailbox-duplicate", err.code.name());
        assert_eq!("Cannot create mailbox `Work`: it exists already", err.text);
        assert!(err.sources.is_empty());

        let cause = PimError::new(PimErrorCode::Backend, "NO [ALREADYEXISTS]");
        let err = pim_mailbox_duplicate("Work", Some(&cause));
        assert_eq!(vec!["backend: NO [ALREADYEXISTS]"], err.sources);

        let children = ["Work/A".to_string(), "Work/B".to_string()];
        let err = pim_mailbox_holds("Maildir", "Work", &children);
        let text = "Cannot delete Maildir `Work`: it holds `Work/A`, `Work/B`; delete them first";
        assert_eq!(text, err.text);
    }
}
