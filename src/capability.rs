//! # Capability
//!
//! What a backend serves, as plain data known without connecting: each
//! capability, [`PimCapability`], each option of the envelope search,
//! [`PimSearchOption`], and how well a backend serves one,
//! [`PimSupport`]. A binding declares its rows through
//! [`PimCapabilities`]; an application reads them to refuse a capability
//! before credentials are asked, and to document and list what it
//! serves.

use core::{error::Error, fmt, str::FromStr};

/// A capability, named by [`fmt::Display`] and read back by [`FromStr`]:
/// `mailbox.list`, `envelope.search.mid`, `card.update.if-match`.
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
    /// Listing the address books.
    AddressbookList,
    /// Creating an address book.
    AddressbookCreate,
    /// Creating an address book under an id the caller chooses.
    AddressbookCreateId,
    /// Updating what an address book shows, its name first.
    AddressbookUpdate,
    /// Deleting an address book and the cards it holds.
    AddressbookDelete,
    /// Updating the description of an address book.
    AddressbookUpdateDescription,
    /// Updating the colour of an address book.
    AddressbookUpdateColor,
    /// Listing an address book's cards.
    CardList,
    /// Reading a card.
    CardRead,
    /// Searching the cards.
    CardSearch,
    /// Ordering a card search by its best match.
    CardSearchSort,
    /// Adding a card to an address book.
    CardAdd,
    /// Updating a card.
    CardUpdate,
    /// Deleting a card.
    CardDelete,
    /// Updating a card only at the version the caller names.
    CardUpdateIfMatch,
    /// Deleting a card only at the version the caller names.
    CardDeleteIfMatch,
    /// Listing the calendars.
    CalendarList,
    /// Creating a calendar.
    CalendarCreate,
    /// Creating a calendar under an id the caller chooses.
    CalendarCreateId,
    /// Updating what a calendar shows, its name first.
    CalendarUpdate,
    /// Deleting a calendar and the events it holds.
    CalendarDelete,
    /// Updating the description of a calendar.
    CalendarUpdateDescription,
    /// Updating the colour of a calendar.
    CalendarUpdateColor,
    /// Listing a calendar's events.
    EventList,
    /// Reading an event.
    EventRead,
    /// Searching the events.
    EventSearch,
    /// Adding an event to a calendar.
    EventAdd,
    /// Updating an event.
    EventUpdate,
    /// Deleting an event.
    EventDelete,
    /// Updating an event only at the version the caller names.
    EventUpdateIfMatch,
    /// Deleting an event only at the version the caller names.
    EventDeleteIfMatch,
    /// Creating the online meeting an event asks for.
    EventAddOnlineMeeting,
    /// Choosing the guests the server mails about a write.
    EventUpdateSendUpdates,
}

/// Names each capability but the options of the envelope search, with its
/// domain: a capability left out does not build.
macro_rules! capability_names {
    ($($domain:ident { $($capability:ident $name:literal,)* })*) => {
        const NAMES: &[(PimCapability, &str)] = &[
            $($((PimCapability::$capability, $name),)*)*
        ];

        impl PimCapability {
            /// The domain it belongs to.
            pub const fn domain(self) -> PimDomain {
                match self {
                    Self::Search(_) => PimDomain::Mail,
                    $($(Self::$capability => PimDomain::$domain,)*)*
                }
            }
        }

        impl fmt::Display for PimCapability {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    Self::Search(option) => write!(f, "{SEARCH_PREFIX}{}", option.word()),
                    $($(Self::$capability => f.write_str($name),)*)*
                }
            }
        }
    };
}

capability_names! {
    Mail {
        MailboxList "mailbox.list",
        MailboxCreate "mailbox.create",
        MailboxRename "mailbox.rename",
        MailboxDelete "mailbox.delete",
        EnvelopeList "envelope.list",
        EnvelopeSearch "envelope.search",
        MessageRead "message.read",
        AttachmentList "attachment.list",
        MessageAdd "message.add",
        MessageFile "message.file",
        MessageCopy "message.copy",
        MessageMove "message.move",
        MessageRemove "message.remove",
        MessageTrash "message.trash",
        FlagsSeen "flags.seen",
        FlagsAnswered "flags.answered",
        FlagsFlagged "flags.flagged",
        FlagsDraft "flags.draft",
        FlagsImportant "flags.important",
        FlagsJunk "flags.junk",
        Submit "submit",
        SubmitCopy "submit.copy",
        Vacation "vacation",
    }
    Contact {
        AddressbookList "addressbook.list",
        AddressbookCreate "addressbook.create",
        AddressbookCreateId "addressbook.create.id",
        AddressbookUpdate "addressbook.update",
        AddressbookDelete "addressbook.delete",
        AddressbookUpdateDescription "addressbook.update.description",
        AddressbookUpdateColor "addressbook.update.color",
        CardList "card.list",
        CardRead "card.read",
        CardSearch "card.search",
        CardSearchSort "card.search.sort",
        CardAdd "card.add",
        CardUpdate "card.update",
        CardDelete "card.delete",
        CardUpdateIfMatch "card.update.if-match",
        CardDeleteIfMatch "card.delete.if-match",
    }
    Calendar {
        CalendarList "calendar.list",
        CalendarCreate "calendar.create",
        CalendarCreateId "calendar.create.id",
        CalendarUpdate "calendar.update",
        CalendarDelete "calendar.delete",
        CalendarUpdateDescription "calendar.update.description",
        CalendarUpdateColor "calendar.update.color",
        EventList "event.list",
        EventRead "event.read",
        EventSearch "event.search",
        EventAdd "event.add",
        EventUpdate "event.update",
        EventDelete "event.delete",
        EventUpdateIfMatch "event.update.if-match",
        EventDeleteIfMatch "event.delete.if-match",
        EventAddOnlineMeeting "event.add.online-meeting",
        EventUpdateSendUpdates "event.update.send-updates",
    }
}

/// What the name of a search option of the envelopes starts with.
const SEARCH_PREFIX: &str = "envelope.search.";

/// The failure of reading a [`PimCapability`] from a name none has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PimCapabilityParseError;

impl fmt::Display for PimCapabilityParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown capability")
    }
}

impl Error for PimCapabilityParseError {}

impl FromStr for PimCapability {
    type Err = PimCapabilityParseError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        if let Some(word) = name.strip_prefix(SEARCH_PREFIX) {
            let mut options = PimSearchOption::CLAUSES
                .iter()
                .chain(&PimSearchOption::SORTS);
            let option = options.find(|option| option.word() == word);
            return option
                .map(|option| Self::Search(*option))
                .ok_or(PimCapabilityParseError);
        }

        let known = NAMES.iter().find(|(_, known)| *known == name);
        known
            .map(|(capability, _)| *capability)
            .ok_or(PimCapabilityParseError)
    }
}

/// A domain of capabilities, which an enum of backends delegates whole to
/// the variants naming it ([`pim_backend!`](crate::pim_backend)).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimDomain {
    /// The mailboxes and their messages.
    Mail,
    /// The address books and their cards.
    Contact,
    /// The calendars and their events.
    Calendar,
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

    /// Every order, as the help lists them.
    pub const SORTS: [Self; 5] = [
        Self::SortNewestFirst,
        Self::SortOldestFirst,
        Self::SortTitle,
        Self::SortSender,
        Self::SortRelevance,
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
    use alloc::{string::ToString, vec::Vec};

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

    /// The keys Cardamum and Calendula 1.0.0 print, in their order.
    const KEYS: [&str; 33] = [
        "addressbook.list",
        "addressbook.create",
        "addressbook.create.id",
        "addressbook.update",
        "addressbook.delete",
        "addressbook.update.description",
        "addressbook.update.color",
        "card.list",
        "card.read",
        "card.search",
        "card.search.sort",
        "card.add",
        "card.update",
        "card.delete",
        "card.update.if-match",
        "card.delete.if-match",
        "calendar.list",
        "calendar.create",
        "calendar.create.id",
        "calendar.update",
        "calendar.delete",
        "calendar.update.description",
        "calendar.update.color",
        "event.list",
        "event.read",
        "event.search",
        "event.add",
        "event.update",
        "event.delete",
        "event.update.if-match",
        "event.delete.if-match",
        "event.add.online-meeting",
        "event.update.send-updates",
    ];

    #[test]
    fn the_keys_of_cards_and_events_read_back_as_the_applications_print_them() {
        let own = NAMES
            .iter()
            .filter(|(capability, _)| capability.domain() != PimDomain::Mail)
            .map(|(capability, _)| capability.to_string());
        assert_eq!(Vec::from(KEYS), Vec::from_iter(own));
        for key in KEYS {
            let capability = key.parse::<PimCapability>().unwrap();
            assert_eq!(key, capability.to_string());
        }
    }

    #[test]
    fn a_search_option_reads_back_and_an_unknown_name_does_not() {
        let options = PimSearchOption::CLAUSES
            .iter()
            .chain(&PimSearchOption::SORTS);
        for option in options {
            let search = PimCapability::Search(*option);
            assert_eq!(Ok(search), search.to_string().parse());
        }
        for name in ["", "card", "envelope.search.size", "Card.List"] {
            assert_eq!(Err(PimCapabilityParseError), name.parse::<PimCapability>());
        }
    }

    #[test]
    fn a_capability_belongs_to_the_domain_of_its_item() {
        assert_eq!(PimDomain::Contact, PimCapability::CardSearchSort.domain());
        assert_eq!(PimDomain::Calendar, PimCapability::EventAdd.domain());
        let mid = PimCapability::Search(PimSearchOption::Mid);
        assert_eq!(PimDomain::Mail, mid.domain());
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
