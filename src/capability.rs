//! # Capability
//!
//! What a backend serves, as plain data known without connecting: each
//! capability, [`PimCapability`], each option of the envelope search,
//! [`PimSearchOption`], and how well a backend serves one,
//! [`PimSupport`]. A binding declares its rows through
//! [`PimCapabilities`]; an application reads them to refuse a capability
//! before credentials are asked, and to document and list what it
//! serves.

use core::fmt;

/// A capability, named by [`fmt::Display`]: `mailbox.list`,
/// `envelope.search.mid`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimCapability {
    /// Listing the mailboxes.
    MailboxList,
    /// Creating a mailbox, at the top or under another.
    MailboxCreate,
    /// Renaming a mailbox, its parent kept.
    MailboxRename,
    /// Deleting a mailbox and the messages it holds.
    MailboxDelete,
    /// Listing a mailbox's envelopes.
    EnvelopeList,
    /// Searching a mailbox's envelopes.
    EnvelopeSearch,
    /// One clause or order of the envelope search.
    Search(PimSearchOption),
    /// Reading a message.
    MessageRead,
    /// Listing and downloading a message's attachments.
    AttachmentList,
    /// Adding a message to a mailbox.
    MessageAdd,
    /// Filing the copy of a message just sent, served by every backend
    /// adding messages and by one filing its sends itself.
    MessageFile,
    /// Copying messages to another mailbox.
    MessageCopy,
    /// Moving messages to another mailbox.
    MessageMove,
    /// Removing messages for good.
    MessageRemove,
    /// Moving messages to the trash.
    MessageTrash,
    /// Adding and removing `\Seen`.
    FlagsSeen,
    /// Adding and removing `\Answered`.
    FlagsAnswered,
    /// Adding and removing `\Flagged`.
    FlagsFlagged,
    /// Adding and removing `\Draft`.
    FlagsDraft,
    /// Adding and removing `$Important` (RFC 8457).
    FlagsImportant,
    /// Adding and removing `$Junk`.
    FlagsJunk,
    /// Sending a message.
    Submit,
    /// Filing a copy of a sent message.
    SubmitCopy,
    /// Reading and setting the auto-reply.
    Vacation,
}

impl fmt::Display for PimCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Search(option) => return write!(f, "envelope.search.{}", option.word()),
            Self::MailboxList => "mailbox.list",
            Self::MailboxCreate => "mailbox.create",
            Self::MailboxRename => "mailbox.rename",
            Self::MailboxDelete => "mailbox.delete",
            Self::EnvelopeList => "envelope.list",
            Self::EnvelopeSearch => "envelope.search",
            Self::MessageRead => "message.read",
            Self::AttachmentList => "attachment.list",
            Self::MessageAdd => "message.add",
            Self::MessageFile => "message.file",
            Self::MessageCopy => "message.copy",
            Self::MessageMove => "message.move",
            Self::MessageRemove => "message.remove",
            Self::MessageTrash => "message.trash",
            Self::FlagsSeen => "flags.seen",
            Self::FlagsAnswered => "flags.answered",
            Self::FlagsFlagged => "flags.flagged",
            Self::FlagsDraft => "flags.draft",
            Self::FlagsImportant => "flags.important",
            Self::FlagsJunk => "flags.junk",
            Self::Submit => "submit",
            Self::SubmitCopy => "submit.copy",
            Self::Vacation => "vacation",
        };

        f.write_str(name)
    }
}

/// A clause or an order of the envelope search, named by
/// [`Self::word`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimSearchOption {
    /// Words anywhere in the message.
    Text,
    /// Words of the subject.
    Title,
    /// Words of the body.
    Body,
    /// The senders.
    From,
    /// The recipients.
    To,
    /// The carbon-copy recipients.
    Cc,
    /// The blind carbon-copy recipients.
    Bcc,
    /// Any sender or recipient.
    With,
    /// Whether the message is read.
    IsRead,
    /// Whether the message is flagged.
    IsFlagged,
    /// Whether the message is answered.
    IsAnswered,
    /// Whether the message is a draft.
    IsDraft,
    /// A keyword the message carries.
    Tag,
    /// Whether the message holds an attachment.
    HasAttachment,
    /// The day of the `Date:` header.
    Date,
    /// The instant of the `Date:` header.
    DateInstant,
    /// The `Message-ID`.
    Mid,
    /// The newest first.
    SortNewestFirst,
    /// The oldest first.
    SortOldestFirst,
    /// The subject, A to Z.
    SortTitle,
    /// The sender, A to Z.
    SortSender,
    /// The best match first.
    SortRelevance,
}

impl PimSearchOption {
    /// Every clause, the orders aside, in the order the help lists them.
    pub const CLAUSES: [Self; 17] = [
        Self::Text,
        Self::Title,
        Self::Body,
        Self::From,
        Self::To,
        Self::Cc,
        Self::Bcc,
        Self::With,
        Self::IsRead,
        Self::IsFlagged,
        Self::IsAnswered,
        Self::IsDraft,
        Self::Tag,
        Self::HasAttachment,
        Self::Date,
        Self::DateInstant,
        Self::Mid,
    ];

    /// The option as the query language names its field, the orders
    /// prefixed `sort.`.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Title => "title",
            Self::Body => "body",
            Self::From => "from",
            Self::To => "to",
            Self::Cc => "cc",
            Self::Bcc => "bcc",
            Self::With => "with",
            Self::IsRead => "is.read",
            Self::IsFlagged => "is.flagged",
            Self::IsAnswered => "is.answered",
            Self::IsDraft => "is.draft",
            Self::Tag => "tag",
            Self::HasAttachment => "has.attachment",
            Self::Date => "date",
            Self::DateInstant => "date.instant",
            Self::Mid => "mid",
            Self::SortNewestFirst => "sort.newest-first",
            Self::SortOldestFirst => "sort.oldest-first",
            Self::SortTitle => "sort.title",
            Self::SortSender => "sort.sender",
            Self::SortRelevance => "sort.relevance",
        }
    }
}

/// How well a backend serves a capability, the note saying what the
/// level leaves out: a reason a user reads, 50 characters at most,
/// naming no application and no RFC.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimSupport {
    /// Served with the result every declarer gives.
    Full,
    /// Served, the note saying what differs or is missing.
    Partial(&'static str),
    /// Served when the server advertises what it needs, the note saying
    /// what; refused once connected otherwise.
    Server(&'static str),
    /// Not served, the note saying why and what serves it instead.
    None(&'static str),
}

impl PimSupport {
    /// What the level leaves out, `None` for a full one.
    pub fn note(self) -> Option<&'static str> {
        match self {
            Self::Full => None,
            Self::Partial(note) | Self::Server(note) | Self::None(note) => Some(note),
        }
    }

    /// Whether the capability is served at all, maybe in part.
    pub fn is_served(self) -> bool {
        !matches!(self, Self::None(_))
    }
}

/// The capabilities a backend declares, each once with how well it serves
/// it, one it leaves out being one it does not serve.
pub trait PimCapabilities {
    /// The rows, in the order the backend declares them.
    const CAPABILITIES: &'static [(PimCapability, PimSupport)];

    /// How this configuration serves `capability`, `None` when it does
    /// not: the declared rows by default, a configuration enabling or
    /// disabling one overriding it.
    fn support(&self, capability: PimCapability) -> Option<PimSupport> {
        pim_capability_support(Self::CAPABILITIES, capability)
    }
}

/// How `rows` serve `capability`, `None` when they leave it out;
/// filing a sent copy left out is served as adding a message is.
pub fn pim_capability_support(
    rows: &[(PimCapability, PimSupport)],
    capability: PimCapability,
) -> Option<PimSupport> {
    let row = rows.iter().find(|(declared, _)| *declared == capability);
    match (capability, row) {
        (_, Some((_, support))) => Some(*support),
        (PimCapability::MessageFile, None) => {
            pim_capability_support(rows, PimCapability::MessageAdd)
        }
        (_, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use crate::capability::*;

    #[test]
    fn a_name_reads_target_then_verb() {
        assert_eq!("message.move", PimCapability::MessageMove.to_string());
        assert_eq!("flags.answered", PimCapability::FlagsAnswered.to_string());
        let mid = PimCapability::Search(PimSearchOption::Mid);
        assert_eq!("envelope.search.mid", mid.to_string());
        let newest = PimCapability::Search(PimSearchOption::SortNewestFirst);
        assert_eq!("envelope.search.sort.newest-first", newest.to_string());
    }

    #[test]
    fn a_row_left_out_is_not_served() {
        let rows = [
            (PimCapability::Submit, PimSupport::Full),
            (PimCapability::SubmitCopy, PimSupport::Partial("two steps")),
        ];
        let copy = pim_capability_support(&rows, PimCapability::SubmitCopy);
        assert_eq!(Some("two steps"), copy.and_then(PimSupport::note));
        assert_eq!(None, pim_capability_support(&rows, PimCapability::Vacation));
        assert!(!PimSupport::None("no").is_served());
        assert!(PimSupport::Server("ext").is_served());
    }
}
