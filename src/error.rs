//! # Error
//!
//! The one error of the contract, [`PimError`]: a stable code and the
//! text the user reads, with its causes.

use core::{error::Error, fmt, iter, mem};

use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};

/// What went wrong, as a stable number and a kebab-case name.
#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum PimErrorCode {
    /// The backend does not serve the capability.
    Unsupported = 1,
    /// A secret could not be resolved.
    Secret = 3,
    /// A session could not be opened.
    Session = 4,
    /// The backend failed, for no reason the contract names.
    Backend = 5,
    /// A mailbox could not be read.
    MailboxUnreadable = 6,
    /// No mailbox answers to the name.
    MailboxNotFound = 7,
    /// A message could not be read.
    MessageUnreadable = 8,
    /// A message cannot be carried as it is.
    MessageInvalid = 9,
    /// The server refused a recipient.
    RecipientRefused = 10,
    /// The server refused the request to the user.
    PermissionDenied = 11,
    /// The request would exceed a quota.
    QuotaExceeded = 12,
    /// The server throttles the requests.
    RateLimited = 13,
    /// A mailbox of that name exists already.
    MailboxDuplicate = 14,
    /// No message answers to the id in the mailbox.
    MessageNotFound = 15,
    /// A store held by someone else, such as a local store's lock, to try
    /// again later.
    Busy = 16,
    /// The backend cannot search a clause of the query.
    SearchUnsupported = 17,
    /// No address book answers to the id.
    AddressbookNotFound = 18,
    /// An address book of that id exists already.
    AddressbookDuplicate = 19,
    /// No card answers to the id in the address book.
    CardNotFound = 20,
    /// A card could not be read.
    CardUnreadable = 21,
    /// A card cannot be stored as it is.
    CardInvalid = 22,
    /// No calendar answers to the id.
    CalendarNotFound = 23,
    /// A calendar of that id exists already.
    CalendarDuplicate = 24,
    /// No event answers to the id in the calendar.
    EventNotFound = 25,
    /// An event could not be read.
    EventUnreadable = 26,
    /// An event cannot be stored as it is.
    EventInvalid = 27,
    /// The item is no longer at the version the write names.
    PreconditionFailed = 28,
    /// The collection holds an item of that `UID` already.
    ItemDuplicate = 29,
    /// The body of the item is not local yet.
    BodyPending = 30,
    /// The backend does not read the token of a page.
    PageTokenInvalid = 31,
    /// The connection to the backend was lost: the stream ended, the
    /// network failed or a command timed out.
    Disconnected = 32,
}

impl PimErrorCode {
    /// The kebab-case name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::Secret => "secret",
            Self::Session => "session",
            Self::Backend => "backend",
            Self::MailboxUnreadable => "mailbox-unreadable",
            Self::MailboxNotFound => "mailbox-not-found",
            Self::MessageUnreadable => "message-unreadable",
            Self::MessageInvalid => "message-invalid",
            Self::RecipientRefused => "recipient-refused",
            Self::PermissionDenied => "permission-denied",
            Self::QuotaExceeded => "quota-exceeded",
            Self::RateLimited => "rate-limited",
            Self::MailboxDuplicate => "mailbox-duplicate",
            Self::MessageNotFound => "message-not-found",
            Self::Busy => "busy",
            Self::SearchUnsupported => "search-unsupported",
            Self::AddressbookNotFound => "addressbook-not-found",
            Self::AddressbookDuplicate => "addressbook-duplicate",
            Self::CardNotFound => "card-not-found",
            Self::CardUnreadable => "card-unreadable",
            Self::CardInvalid => "card-invalid",
            Self::CalendarNotFound => "calendar-not-found",
            Self::CalendarDuplicate => "calendar-duplicate",
            Self::EventNotFound => "event-not-found",
            Self::EventUnreadable => "event-unreadable",
            Self::EventInvalid => "event-invalid",
            Self::PreconditionFailed => "precondition-failed",
            Self::ItemDuplicate => "item-duplicate",
            Self::BodyPending => "body-pending",
            Self::PageTokenInvalid => "page-token-invalid",
            Self::Disconnected => "disconnected",
        }
    }
}

/// The one error of the contract: a code, the text the user reads and the
/// causes printed below it, outermost first.
#[derive(Debug)]
pub struct PimError {
    /// What went wrong.
    pub code: PimErrorCode,
    /// The text the user reads.
    pub text: String,
    /// The causes, outermost first.
    pub sources: Vec<String>,
    /// The error the backend failed with, for the host to read back what the
    /// code does not name: a store its own, a write what it did before
    /// failing ([`PimNoted`](crate::collection::PimNoted)).
    pub origin: Option<Box<dyn Error + Send + Sync>>,
}

impl PimError {
    /// The error worded `text`, without causes.
    pub fn new(code: PimErrorCode, text: impl ToString) -> Self {
        let (text, sources) = (text.to_string(), Vec::new());
        Self {
            code,
            text,
            sources,
            origin: None,
        }
    }

    /// The error worded as `err`, its causes as the sources.
    pub fn caused(code: PimErrorCode, err: &dyn Error) -> Self {
        let sources = iter::successors(err.source(), |err| (*err).source());
        let sources = sources.map(ToString::to_string).collect();
        let text = err.to_string();
        Self {
            code,
            text,
            sources,
            origin: None,
        }
    }

    /// The error worded as `err`, its causes as the sources, `err` kept as
    /// its origin.
    pub fn originated(code: PimErrorCode, err: impl Error + Send + Sync + 'static) -> Self {
        let mut caused = Self::caused(code, &err);
        caused.origin = Some(Box::new(err));
        caused
    }

    /// The error worded `text`, `err` then its causes as the sources.
    pub fn wrapped(code: PimErrorCode, text: impl ToString, err: &dyn Error) -> Self {
        Self::caused(code, err).wrap(code, text)
    }

    /// The error worded `text`, this one then its causes as the sources.
    pub fn wrap(mut self, code: PimErrorCode, text: impl ToString) -> Self {
        let cause = mem::replace(&mut self.text, text.to_string());
        self.sources.insert(0, cause);
        self.code = code;
        self
    }
}

impl fmt::Display for PimError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.code.name(), self.text)
    }
}

impl Error for PimError {}

/// The result of every capability.
pub type Result<T> = core::result::Result<T, PimError>;

/// Text a server gave, its control and bidi characters replaced by U+FFFD,
/// safe to print on a terminal.
pub fn pim_text_sanitize(text: &str) -> String {
    let bidi = |c| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let safe = text.chars().map(|c| match c.is_control() || bidi(c) {
        true => char::REPLACEMENT_CHARACTER,
        false => c,
    });
    safe.collect()
}

#[cfg(test)]
mod tests {
    use alloc::{string::String, vec};

    use crate::error::*;

    #[test]
    fn sanitize_replaces_control_and_bidi_characters() {
        let text = "a\x1b[31mb\u{202e}c\u{2066}d\ne\tf é";
        let safe = "a\u{fffd}[31mb\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}f é";
        assert_eq!(safe, pim_text_sanitize(text));
    }

    /// The text the user read becomes the first cause of the new one.
    #[test]
    fn wrap_pushes_the_text_down_the_sources_and_recodes() {
        let mut err = PimError::new(PimErrorCode::Backend, "inner");
        err.sources.push(String::from("cause"));
        let err = err.wrap(PimErrorCode::MailboxNotFound, "outer");

        assert_eq!("outer", err.text);
        assert_eq!(vec!["inner", "cause"], err.sources);
        assert_eq!("mailbox-not-found: outer", err.to_string());
    }

    /// The origin reads back as the error it was, the text worded as it.
    #[test]
    fn an_origin_reads_back_as_the_error_it_was() {
        let cause = PimError::new(PimErrorCode::Busy, "locked");
        let err = PimError::originated(PimErrorCode::Backend, cause);

        assert_eq!("busy: locked", err.text);
        let origin = err.origin.unwrap().downcast::<PimError>().unwrap();
        assert_eq!(vec![String::from("locked")], vec![origin.text]);
    }
}
