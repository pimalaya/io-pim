//! # Search
//!
//! The envelope search capability, [`PimEnvelopeSearch`], its params,
//! [`PimEnvelopeSearchParams`], the search they carry, [`PimSearch`]: a
//! filter, [`PimSearchFilter`], an order, [`PimSearchSort`]; the request
//! a binding holding raw messages asks the host to tell a hit,
//! [`PimSearchMatch`]; the refusal of a clause a backend cannot search,
//! [`pim_search_unsupported`], and the order a binding sorting envelopes
//! itself keeps, [`pim_envelopes_sort`].

use core::{cmp::Reverse, fmt};

use alloc::{boxed::Box, format, string::String, vec::Vec};

use chrono::{DateTime, FixedOffset, NaiveDate};
use io_free::{io::Io, slot::Route, vocab::Request};

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::{
        envelope::{PimAddress, PimEnvelope, PimEnvelopes},
        flag::PimFlag,
    },
    session::PimBackend,
};

/// The envelopes of a mailbox the search keeps, in the order of the
/// search, else the backend's, unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimEnvelopeSearch<V>: PimBackend {
    /// Searches a page of envelopes.
    async fn envelope_search(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimEnvelopeSearchParams<'_>,
    ) -> Result<PimEnvelopes> {
        Err(PimError::new(PimErrorCode::Unsupported, "envelope search"))
    }
}

/// What an envelope search asks: the envelopes of `mailbox` `search`
/// keeps, page `page`, from 1, of `size` envelopes, every one without a
/// size.
#[derive(Clone, Copy, Debug)]
pub struct PimEnvelopeSearchParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The search.
    pub search: &'a PimSearch<'a>,
    /// The page, from 1.
    pub page: u32,
    /// The envelopes per page, every one without a size.
    pub size: Option<u32>,
    /// Whether each envelope tells if its message holds an attachment,
    /// read as [`PimEnvelopeListParams`] reads it.
    ///
    /// [`PimEnvelopeListParams`]: crate::mail::envelope::PimEnvelopeListParams
    pub attachment: bool,
}

/// A search: the filter a server search translates, every message
/// without one; the order, the backend's own without one. A backend
/// reading raw messages asks the host instead, through
/// [`PimSearchMatch`].
#[derive(Debug)]
pub struct PimSearch<'a> {
    /// The filter.
    pub filter: Option<&'a PimSearchFilter>,
    /// The order.
    pub sort: Option<&'a PimSearchSort>,
}

/// Whether a raw message with its flags is a hit of the search, asked of
/// the host evaluating the query the application parsed.
pub enum PimSearchMatch {}

/// A message [`PimSearchMatch`] asks about.
pub struct PimSearchMatchParams {
    /// The raw message.
    pub raw: Vec<u8>,
    /// Its flags.
    pub flags: Vec<PimFlag>,
}

impl Request for PimSearchMatch {
    type Params = PimSearchMatchParams;
    type Output<'a> = bool;
}

/// The request is served alone, its own slot.
impl Route for PimSearchMatch {
    type Slot = Self;
}

/// The conditions a mail server searches, joined by three operators. A
/// date reads the `Date:` header, the sent-at.
#[derive(Clone, Debug)]
pub enum PimSearchFilter {
    /// Both conditions.
    And(Box<PimSearchFilter>, Box<PimSearchFilter>),
    /// Either condition.
    Or(Box<PimSearchFilter>, Box<PimSearchFilter>),
    /// Not the condition.
    Not(Box<PimSearchFilter>),
    /// Sent on that day.
    Date(NaiveDate),
    /// Sent after that day.
    AfterDate(NaiveDate),
    /// Sent before that day.
    BeforeDate(NaiveDate),
    /// Sent after that instant, to the second.
    AfterInstant(DateTime<FixedOffset>),
    /// Sent before that instant, to the second.
    BeforeInstant(DateTime<FixedOffset>),
    /// The text anywhere, a header or a text body.
    Text(PimSearchText),
    /// The text in `From:`.
    From(PimSearchText),
    /// The text in `To:`.
    To(PimSearchText),
    /// The text in `Cc:`.
    Cc(PimSearchText),
    /// The text in `Bcc:`.
    Bcc(PimSearchText),
    /// The text in `From:`, `To:`, `Cc:` or `Bcc:`.
    Address(PimSearchText),
    /// The text in `Subject:`.
    Subject(PimSearchText),
    /// The text in a text body.
    Body(PimSearchText),
    /// Carrying the flag.
    Flag(PimFlag),
    /// Holding an attachment.
    Attachment,
    /// The message of that `Message-ID:`, bare.
    MessageId(String),
}

/// The text of a condition: a word, a prefix or a phrase.
#[derive(Clone, Debug)]
pub struct PimSearchText {
    /// The text, without quotes or wildcard.
    pub text: String,
    /// Whether its words match together, in order.
    pub phrase: bool,
    /// Whether it is a prefix.
    pub prefix: bool,
}

/// An order: a key and its direction.
#[derive(Clone, Copy, Debug)]
pub struct PimSearchSort {
    /// The key.
    pub key: PimSearchSortKey,
    /// Whether the greatest come first.
    pub descending: bool,
}

/// What envelopes sort by, as an IMAP server reads it (RFC 5256 section
/// 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PimSearchSortKey {
    /// The `Date:` header.
    Date,
    /// The local part of the first sender, ASCII case folded.
    From,
    /// The base subject, ASCII case folded.
    Subject,
}

/// The text as the query language writes it: a phrase quoted, a prefix
/// followed by its `*`.
impl fmt::Display for PimSearchText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.phrase, self.prefix) {
            (true, _) => write!(f, "\"{}\"", self.text.replace('"', " ")),
            (false, true) => write!(f, "{}*", Quoted(&self.text)),
            (false, false) => write!(f, "{}", Quoted(&self.text)),
        }
    }
}

/// The filter as the query language writes it, for a refusal to quote.
impl fmt::Display for PimSearchFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::And(left, right) => write!(f, "({left} {right})"),
            Self::Or(left, right) => write!(f, "({left} or {right})"),
            Self::Not(inner) => write!(f, "not {inner}"),
            Self::Date(date) => write!(f, "date:{date}"),
            Self::AfterDate(date) => write!(f, "date:{}..", date.succ_opt().unwrap_or(*date)),
            Self::AfterInstant(instant) => write!(f, "date:{}..", instant.to_rfc3339()),
            Self::BeforeDate(date) => write!(f, "date:..{}", date.pred_opt().unwrap_or(*date)),
            Self::BeforeInstant(instant) => write!(f, "date:..{}", instant.to_rfc3339()),
            Self::Text(text) => write!(f, "{text}"),
            Self::From(text) => write!(f, "from:{text}"),
            Self::To(text) => write!(f, "to:{text}"),
            Self::Cc(text) => write!(f, "cc:{text}"),
            Self::Bcc(text) => write!(f, "bcc:{text}"),
            Self::Address(text) => write!(f, "with:{text}"),
            Self::Subject(text) => write!(f, "subject:{text}"),
            Self::Body(text) => write!(f, "body:{text}"),
            Self::Flag(flag) => match flag.raw.as_str() {
                "\\Seen" => write!(f, "is:read"),
                "\\Flagged" => write!(f, "is:flagged"),
                "\\Answered" => write!(f, "is:answered"),
                "\\Draft" => write!(f, "is:draft"),
                raw => write!(f, "tag:{raw}"),
            },
            Self::Attachment => write!(f, "has:attachment"),
            Self::MessageId(id) => write!(f, "mid:{}", Quoted(id)),
        }
    }
}

/// A text quoted when it holds a blank, a parenthesis, a double quote or
/// a colon.
struct Quoted<'a>(&'a str);

impl fmt::Display for Quoted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.contains([' ', '(', ')', '"', ':']) {
            true => write!(f, "\"{}\"", self.0.replace('"', " ")),
            false => write!(f, "{}", self.0),
        }
    }
}

/// The refusal of `clause`, which the backend cannot search, saying why.
pub fn pim_search_unsupported(clause: &PimSearchFilter, reason: &str) -> PimError {
    let text = format!("Cannot search `{clause}`: {reason}");
    PimError::new(PimErrorCode::SearchUnsupported, text)
}

/// Sorts envelopes in the order `sort` gives, the most recent first
/// without one (undated last); envelopes equal on the key keep their
/// order.
pub fn pim_envelopes_sort(envelopes: &mut [PimEnvelope], sort: Option<&PimSearchSort>) {
    let Some(sort) = sort else {
        envelopes.sort_by_key(|envelope| Reverse(envelope.date));
        return;
    };

    let folded = |text: &str| Vec::from_iter(text.bytes().map(|b| b.to_ascii_uppercase()));
    let local = |addresses: &[PimAddress]| {
        let email = addresses
            .first()
            .map_or("", |address| address.email.as_str());
        folded(email.rsplit_once('@').map_or(email, |(local, _)| local))
    };
    let subject = |e: &PimEnvelope| folded(&base_subject(e.subject.as_deref().unwrap_or_default()));

    envelopes.sort_by(|left, right| {
        let order = match sort.key {
            PimSearchSortKey::Date => left.date.cmp(&right.date),
            PimSearchSortKey::From => local(&left.from).cmp(&local(&right.from)),
            PimSearchSortKey::Subject => subject(left).cmp(&subject(right)),
        };
        match sort.descending {
            true => order.reverse(),
            false => order,
        }
    });
}

/// The base subject of a decoded subject (RFC 5256 section 2.1): blanks
/// collapsed, `(fwd)`, `Re:`, `Fw:`, `Fwd:`, `[blob]` and `[fwd: ...]`
/// cut.
fn base_subject(subject: &str) -> String {
    let mut base = Vec::from_iter(subject.split_whitespace()).join(" ");

    loop {
        loop {
            let trimmed = base.trim_end();
            let trimmed = match trimmed.len().checked_sub(5) {
                Some(at)
                    if trimmed.is_char_boundary(at)
                        && trimmed[at..].eq_ignore_ascii_case("(fwd)") =>
                {
                    &trimmed[..at]
                }
                _ => trimmed,
            };
            if trimmed.len() == base.len() {
                break;
            }
            base.truncate(trimmed.len());
        }

        loop {
            let mut rest = base.as_str();
            while let Some(after) = strip_leader(rest) {
                rest = after;
            }
            if let Some(after) = strip_blob(rest)
                && !after.is_empty()
            {
                rest = after;
            }
            if rest.len() == base.len() {
                break;
            }
            base = String::from(rest);
        }

        let unwrapped = base
            .get(..5)
            .filter(|head| head.eq_ignore_ascii_case("[fwd:"))
            .and_then(|_| base.strip_suffix(']'))
            .map(|inner| String::from(&inner[5..]));
        match unwrapped {
            Some(inner) => base = inner,
            None => return base,
        }
    }
}

/// Strips one `subj-leader`: a leading blank, or blobs followed by `re`,
/// `fw` or `fwd`, blanks, an optional blob and a colon.
fn strip_leader(s: &str) -> Option<&str> {
    if let Some(rest) = s.strip_prefix(' ') {
        return Some(rest);
    }

    let mut rest = s;
    while let Some(after) = strip_blob(rest) {
        rest = after;
    }

    let prefixed = |prefix: &str| {
        let head = rest.get(..prefix.len())?;
        head.eq_ignore_ascii_case(prefix)
            .then(|| &rest[prefix.len()..])
    };
    let rest = prefixed("re")
        .or_else(|| prefixed("fwd"))
        .or_else(|| prefixed("fw"))?;
    let rest = rest.trim_start_matches(' ');
    strip_blob(rest).unwrap_or(rest).strip_prefix(':')
}

/// Strips one `subj-blob`: a bracketed text holding no bracket, and the
/// blanks after it.
fn strip_blob(s: &str) -> Option<&str> {
    let inner = s.strip_prefix('[')?;
    let end = inner.find(['[', ']'])?;
    let rest = inner[end..].strip_prefix(']')?;
    Some(rest.trim_start_matches(' '))
}

#[cfg(test)]
mod tests {
    use alloc::{boxed::Box, string::ToString, vec, vec::Vec};

    use chrono::{DateTime, NaiveDate};

    use crate::mail::{
        envelope::{PimAddress, PimEnvelope},
        flag::PimFlag,
        search::*,
    };

    fn word(text: &str) -> PimSearchText {
        let text = text.to_string();
        PimSearchText {
            text,
            phrase: false,
            prefix: false,
        }
    }

    fn envelope(id: &str, date: Option<&str>, from: &str, subject: &str) -> PimEnvelope {
        PimEnvelope {
            id: id.to_string(),
            date: date.map(|date| DateTime::parse_from_rfc3339(date).unwrap()),
            from: vec![PimAddress {
                name: None,
                email: from.to_string(),
            }],
            subject: Some(subject.to_string()),
            ..Default::default()
        }
    }

    fn sorted(sort: Option<&PimSearchSort>) -> Vec<String> {
        let mut envelopes = vec![
            envelope("a", None, "zed@x", "Re: [list] beta"),
            envelope("b", Some("2026-01-02T00:00:00Z"), "Bob@x", "alpha"),
            envelope(
                "c",
                Some("2026-01-03T00:00:00+01:00"),
                "amy@y",
                "Fwd: Beta (fwd)",
            ),
            envelope("d", Some("2026-01-02T00:00:00Z"), "carl@x", "gamma"),
        ];
        pim_envelopes_sort(&mut envelopes, sort);
        Vec::from_iter(envelopes.into_iter().map(|envelope| envelope.id))
    }

    #[test]
    fn without_an_order_the_most_recent_come_first_undated_last() {
        assert_eq!(vec!["c", "b", "d", "a"], sorted(None));
    }

    /// The local part of the first sender, ASCII case folded, ties kept.
    #[test]
    fn a_sort_by_sender_reads_the_folded_local_part() {
        let mut sort = PimSearchSort {
            key: PimSearchSortKey::From,
            descending: false,
        };
        assert_eq!(vec!["c", "b", "d", "a"], sorted(Some(&sort)));
        sort.descending = true;
        assert_eq!(vec!["a", "d", "b", "c"], sorted(Some(&sort)));
    }

    #[test]
    fn a_sort_by_subject_reads_the_base_subject() {
        let sort = PimSearchSort {
            key: PimSearchSortKey::Subject,
            descending: false,
        };
        assert_eq!(vec!["b", "a", "c", "d"], sorted(Some(&sort)));
    }

    #[test]
    fn a_sort_by_date_ascending_puts_the_undated_first() {
        let sort = PimSearchSort {
            key: PimSearchSortKey::Date,
            descending: false,
        };
        assert_eq!(vec!["a", "b", "d", "c"], sorted(Some(&sort)));
    }

    /// RFC 5256 section 2.1.
    #[test]
    fn the_base_subject_cuts_leaders_blobs_and_trailers() {
        assert_eq!("hello", base_subject("Re: hello"));
        assert_eq!("hello", base_subject("RE: Fw: FWD:hello"));
        assert_eq!("hello", base_subject("[PATCH] Re[2]: hello"));
        assert_eq!("hello", base_subject("[fwd: Re: hello]"));
        assert_eq!("hello", base_subject("hello (fwd) (FWD)"));
        assert_eq!("a b", base_subject("  a \t  b  "));
        assert_eq!("[only]", base_subject("[only]"));
        assert_eq!("Reply", base_subject("Reply"));
    }

    #[test]
    fn a_refusal_quotes_the_clause_as_the_query_language_writes_it() {
        use PimSearchFilter as Q;

        let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let prefix = PimSearchText {
            prefix: true,
            ..word("bo")
        };
        let phrase = PimSearchText {
            phrase: true,
            ..word("a \"b\" c")
        };
        let filter = Q::And(
            Box::new(Q::Or(
                Box::new(Q::From(prefix)),
                Box::new(Q::Not(Box::new(Q::Subject(phrase)))),
            )),
            Box::new(Q::And(
                Box::new(Q::AfterDate(day)),
                Box::new(Q::BeforeDate(day)),
            )),
        );
        let text = "((from:bo* or not subject:\"a  b  c\") (date:2026-11-25.. date:..2026-11-23))";
        assert_eq!(text, filter.to_string());

        let flags = Q::And(
            Box::new(Q::Flag(PimFlag::from_raw("\\Seen"))),
            Box::new(Q::Flag(PimFlag::from_raw("$Junk"))),
        );
        assert_eq!("(is:read tag:$Junk)", flags.to_string());
        assert_eq!("body:\"a:b\"", Q::Body(word("a:b")).to_string());
        assert_eq!("mid:\"x y\"", Q::MessageId("x y".into()).to_string());

        let err = pim_search_unsupported(&Q::Attachment, "no key");
        assert_eq!("search-unsupported", err.code.name());
        assert_eq!("Cannot search `has:attachment`: no key", err.text);
    }
}
