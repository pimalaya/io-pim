//! # Flag
//!
//! A message flag as the backend spells it, the IANA keyword it stands
//! for, and the order the contract keeps flags in.

use alloc::{string::String, vec::Vec};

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
