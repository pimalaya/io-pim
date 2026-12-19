//! # Flag
//!
//! A message flag as the backend spells it, the IANA keyword it stands
//! for, and the order the contract keeps flags in; the flag write,
//! [`PimFlagWrite`], adding, removing or setting flags.

use alloc::{string::String, vec::Vec};

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    session::PimBackend,
};

/// The addition, removal or replacement of the flags of messages,
/// unsupported by default, its refusal named after the op.
///
/// Its futures are `Send`; [`PimFlagWriteLocal`] is the variant for a
/// backend whose are not, which every implementer of this one gets.
pub trait PimFlagWrite<V>: PimBackend<Session: Send> + Send + Sync {
    /// Adds, removes or sets flags, as the op of the params says.
    fn flag_write(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        params: &PimFlagWriteParams<'_>,
    ) -> impl Future<Output = Result<PimFlagged>> + Send {
        let refused = flag_write_unsupported(params.op);
        async { Err(refused) }
    }
}

/// [`PimFlagWrite`] for a backend whose futures are not `Send`, run by
/// blocking hosts only.
#[allow(async_fn_in_trait)]
pub trait PimFlagWriteLocal<V>: PimBackend {
    /// Adds, removes or sets flags, as the op of the params says.
    async fn flag_write(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        params: &PimFlagWriteParams<'_>,
    ) -> Result<PimFlagged> {
        Err(flag_write_unsupported(params.op))
    }
}

impl<V, T: PimFlagWrite<V>> PimFlagWriteLocal<V> for T {
    async fn flag_write(
        &self,
        io: Io<V>,
        session: &mut Self::Session,
        params: &PimFlagWriteParams<'_>,
    ) -> Result<PimFlagged> {
        PimFlagWrite::flag_write(self, io, session, params).await
    }
}

/// The refusal of a flag write, named after its op.
fn flag_write_unsupported(op: PimFlagOp) -> PimError {
    let name = match op {
        PimFlagOp::Add => "flag add",
        PimFlagOp::Remove => "flag remove",
        PimFlagOp::Set => "flag set",
    };
    PimError::new(PimErrorCode::Unsupported, name)
}

/// What a flag write asks: `flags` written on the messages of `ids` of
/// `mailbox`, as `op` says.
#[derive(Clone, Copy, Debug)]
pub struct PimFlagWriteParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The ids of the messages.
    pub ids: &'a [&'a str],
    /// The flags written.
    pub flags: &'a [PimFlag],
    /// What the write does to the flags a message holds.
    pub op: PimFlagOp,
}

/// What a flag write does to the flags a message holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PimFlagOp {
    /// Adds to them.
    Add,
    /// Removes from them.
    Remove,
    /// Replaces them.
    Set,
}

/// A flag write: how many messages it reached, the error of each one it
/// did not, by id (`None` when the backend could not name it), and how
/// the backend spells each flag it writes.
pub struct PimFlagged {
    /// The number of messages reached.
    pub count: usize,
    /// The error of each message not reached.
    pub errors: Vec<(Option<String>, PimError)>,
    /// Each flag of the params, in order, as the backend writes it.
    pub spellings: Vec<String>,
}

/// The spellings of a backend writing each flag as given, its
/// [`PimFlag::raw`].
pub fn pim_flag_spellings(flags: &[PimFlag]) -> Vec<String> {
    Vec::from_iter(flags.iter().map(|flag| flag.raw.clone()))
}

/// Each keyword in its order, its canonical spelling and its name.
const FLAGS: [(PimFlagIana, &str, &str); 11] = [
    (PimFlagIana::Seen, "\\Seen", "seen"),
    (PimFlagIana::Answered, "\\Answered", "answered"),
    (PimFlagIana::Flagged, "\\Flagged", "flagged"),
    (PimFlagIana::Draft, "\\Draft", "draft"),
    (PimFlagIana::Deleted, "\\Deleted", "deleted"),
    (PimFlagIana::Forwarded, "$Forwarded", "forwarded"),
    (PimFlagIana::Junk, "$Junk", "junk"),
    (PimFlagIana::NotJunk, "$NotJunk", "not-junk"),
    (PimFlagIana::Phishing, "$Phishing", "phishing"),
    (PimFlagIana::Important, "$Important", "important"),
    (PimFlagIana::MdnSent, "$MDNSent", "mdn-sent"),
];

/// A flag as the backend spells it, and the IANA keyword it stands for.
#[derive(Clone, Debug)]
pub struct PimFlag {
    /// The spelling.
    pub raw: String,
    /// The keyword, `None` for one IANA does not register.
    pub iana: Option<PimFlagIana>,
}

impl PimFlag {
    /// A flag as spelled, its keyword read with one leading `\` or `$`
    /// stripped, case insensitive.
    pub fn from_raw(raw: impl Into<String>) -> Self {
        let raw = raw.into();
        let bare = raw.strip_prefix(['\\', '$']).unwrap_or(&raw);
        let known = FLAGS
            .iter()
            .find(|flag| flag.1[1..].eq_ignore_ascii_case(bare));
        let iana = known.map(|flag| flag.0);
        Self { raw, iana }
    }

    /// A keyword in its canonical spelling.
    pub fn from_iana(iana: PimFlagIana) -> Self {
        Self::from_raw(FLAGS[iana as usize].1)
    }
}

/// The IANA mail keywords, in the order flags sort in.
///
/// Refs: <https://www.iana.org/assignments/imap-jmap-keywords>
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PimFlagIana {
    /// Read.
    Seen,
    /// Replied to.
    Answered,
    /// Flagged for attention.
    Flagged,
    /// A draft.
    Draft,
    /// Marked for removal.
    Deleted,
    /// Forwarded.
    Forwarded,
    /// Junk.
    Junk,
    /// Not junk.
    NotJunk,
    /// Phishing.
    Phishing,
    /// Important.
    Important,
    /// Its disposition notification sent.
    MdnSent,
}

impl PimFlagIana {
    /// The kebab-case name.
    pub fn name(self) -> &'static str {
        FLAGS[self as usize].2
    }
}

/// Flags as the contract keeps them, each once: keywords first in their
/// order, the others by their lowercase spelling.
pub fn pim_flags(flags: impl IntoIterator<Item = PimFlag>) -> Vec<PimFlag> {
    let key = |flag: &PimFlag| match flag.iana {
        Some(iana) => (false, Some(iana), String::new()),
        None => (true, None, flag.raw.to_ascii_lowercase()),
    };
    let mut flags = Vec::from_iter(flags);
    flags.sort_by_key(key);
    flags.dedup_by_key(|flag| key(flag));
    flags
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::mail::flag::*;

    #[test]
    fn a_keyword_reads_off_one_prefix_case_insensitive() {
        let iana = |raw: &str| PimFlag::from_raw(raw).iana;
        assert_eq!(Some(PimFlagIana::Seen), iana("\\seen"));
        assert_eq!(Some(PimFlagIana::Junk), iana("$junk"));
        assert_eq!(Some(PimFlagIana::Junk), iana("Junk"));
        assert_eq!(Some(PimFlagIana::NotJunk), iana("$NotJunk"));
        assert_eq!(Some(PimFlagIana::MdnSent), iana("$mdnsent"));
        assert_eq!(None, iana("\\$Junk"));
        assert_eq!(None, iana("Work"));

        let important = PimFlag::from_iana(PimFlagIana::Important);
        assert_eq!("$Important", important.raw);
        assert_eq!("mdn-sent", PimFlagIana::MdnSent.name());
    }

    /// Keywords first in the registry's order, then the others by their
    /// lowercase spelling, each once.
    #[test]
    fn flags_sort_keywords_first_and_keep_each_once() {
        let raws = ["b", "$Junk", "\\SEEN", "A", "\\Seen", "\\Flagged", "B"];
        let flags = pim_flags(raws.map(PimFlag::from_raw));
        let flags = Vec::from_iter(flags.iter().map(|flag| flag.raw.as_str()));
        assert_eq!(["\\SEEN", "\\Flagged", "$Junk", "A", "b"].as_slice(), flags);
    }
}
