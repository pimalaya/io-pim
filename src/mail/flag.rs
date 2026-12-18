//! # Flag
//!
//! A message flag as the backend spells it, the IANA keyword it stands
//! for, and the order the contract keeps flags in; the flag writes,
//! [`PimFlagAdd`], [`PimFlagRemove`] and [`PimFlagSet`], which a backend
//! writing them alike serves at once through [`PimFlagWrite`].

use alloc::{string::String, vec::Vec};

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    session::PimBackend,
};

/// A flag write capability, unsupported by default, served by
/// [`PimFlagWrite`] on a backend writing the three alike.
macro_rules! flag_write {
    ($(#[$doc:meta])* $trait:ident::$method:ident($op:ident, $name:literal)) => {
        $(#[$doc])*
        #[allow(async_fn_in_trait)]
        pub trait $trait<V>: PimBackend {
            /// Writes flags.
            async fn $method(
                &self,
                _io: Io<V>,
                _session: &mut Self::Session,
                _mailbox: &str,
                _ids: &[&str],
                _flags: &[PimFlag],
            ) -> Result<PimFlagged> {
                Err(PimError::new(PimErrorCode::Unsupported, $name))
            }
        }

        impl<V, T: PimFlagWrite<V>> $trait<V> for T {
            async fn $method(
                &self,
                io: Io<V>,
                session: &mut Self::Session,
                mailbox: &str,
                ids: &[&str],
                flags: &[PimFlag],
            ) -> Result<PimFlagged> {
                self.flag_write(io, session, mailbox, ids, flags, PimFlagOp::$op).await
            }
        }
    };
}

flag_write! {
    /// The addition of `flags` to the messages of a mailbox (a name, an id
    /// or a role, as the backend reads it), unsupported by default.
    PimFlagAdd::flag_add(Add, "flag add")
}

flag_write! {
    /// The removal of `flags` from the messages of a mailbox, unsupported
    /// by default.
    PimFlagRemove::flag_remove(Remove, "flag remove")
}

flag_write! {
    /// The replacement of the flags of the messages of a mailbox by
    /// `flags`, unsupported by default.
    PimFlagSet::flag_set(Set, "flag set")
}

/// The three flag writes of a backend writing them alike, each of
/// [`PimFlagAdd`], [`PimFlagRemove`] and [`PimFlagSet`] served by it,
/// unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimFlagWrite<V>: PimBackend {
    /// Adds, removes or sets flags, as `op` says.
    async fn flag_write(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _mailbox: &str,
        _ids: &[&str],
        _flags: &[PimFlag],
        op: PimFlagOp,
    ) -> Result<PimFlagged> {
        let name = match op {
            PimFlagOp::Add => "flag add",
            PimFlagOp::Remove => "flag remove",
            PimFlagOp::Set => "flag set",
        };
        Err(PimError::new(PimErrorCode::Unsupported, name))
    }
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

/// A flag write: how many messages it reached, and the error of each one
/// it did not, by id (`None` when the backend could not name it).
pub struct PimFlagged {
    /// The number of messages reached.
    pub count: usize,
    /// The error of each message not reached.
    pub errors: Vec<(Option<String>, PimError)>,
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
