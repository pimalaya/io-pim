//! # Header
//!
//! How every binding reads a header value: the text of its bytes, the
//! bare ids of a `Message-ID` or an `In-Reply-To` and a date.

use core::str;

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use chrono::{DateTime, FixedOffset};
use mime::codec::{charset::transcode, rfc2047::decode_text};

/// Header bytes as text, UTF-8 when they are, else Windows-1252, line
/// breaks dropped, encoded words decoded, ends trimmed.
pub fn pim_header_decode(bytes: &[u8]) -> String {
    let text = match str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => transcode("windows-1252", bytes).map_or_else(String::new, |t| t.text.into()),
    };
    decode_text(text.replace(['\r', '\n'], "").as_bytes()).into_owned()
}

/// A `Message-ID:` without its blanks and its one pair of angle
/// brackets, `None` when empty.
pub fn pim_message_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix('<')
        .and_then(|id| id.strip_suffix('>'));
    let inner = inner.unwrap_or(trimmed).trim();
    (!inner.is_empty()).then(|| inner.to_string())
}

/// The bare ids of an `In-Reply-To:` value, read off the angle brackets,
/// else split on blanks.
pub fn pim_message_ids(raw: &str) -> Vec<String> {
    match raw.contains('<') {
        true => {
            let ids = raw.split('<').filter_map(|rest| rest.split_once('>'));
            ids.filter_map(|(id, _)| pim_message_id(id)).collect()
        }
        false => raw.split_whitespace().filter_map(pim_message_id).collect(),
    }
}

/// An RFC 2822 date, read again without its day of week when chrono
/// refuses it, as many senders get it wrong.
pub fn pim_date(raw: &str) -> Option<DateTime<FixedOffset>> {
    let raw = raw.trim();
    let bare = match raw.split_once(", ") {
        Some((day, rest)) if day.len() == 3 && day.bytes().all(|b| b.is_ascii_alphabetic()) => rest,
        _ => raw,
    };
    let date = DateTime::parse_from_rfc2822(raw);
    date.or_else(|_| DateTime::parse_from_rfc2822(bare)).ok()
}

#[cfg(test)]
mod tests {
    use alloc::{string::ToString, vec, vec::Vec};

    use crate::mail::header::*;

    #[test]
    fn a_date_with_a_wrong_day_of_week_reads_without_it() {
        let right = pim_date("Tue, 1 Jul 2003 10:52:37 +0200").unwrap();
        let wrong = pim_date("  Mon, 1 Jul 2003 10:52:37 +0200 ").unwrap();
        assert_eq!(right, wrong);
        assert_eq!("2003-07-01T10:52:37+02:00", wrong.to_rfc3339());
        assert_eq!(None, pim_date("Mon, someday"));
        assert_eq!(None, pim_date(""));
    }

    #[test]
    fn a_message_id_loses_its_blanks_and_one_pair_of_brackets() {
        assert_eq!(Some("a@b".to_string()), pim_message_id("  <a@b>  "));
        assert_eq!(Some("a@b".to_string()), pim_message_id("a@b"));
        assert_eq!(Some("<a@b>".to_string()), pim_message_id("<<a@b>>"));
        assert_eq!(Some("a@b".to_string()), pim_message_id("< a@b >"));
        assert_eq!(None, pim_message_id("<>"));
        assert_eq!(None, pim_message_id("  "));
    }

    #[test]
    fn in_reply_to_ids_are_read_off_brackets_else_blanks() {
        let ids = |raw| pim_message_ids(raw);
        let expected: Vec<_> = vec!["a@b", "c@d"];
        assert_eq!(expected, ids("<a@b> <c@d>"));
        assert_eq!(expected, ids("x <a@b> comment<c@d> y"));
        assert_eq!(expected, ids("a@b\r\n c@d"));
        assert!(ids("<a@b").is_empty());
        assert!(ids("<> <  >").is_empty());
    }

    #[test]
    fn header_bytes_fall_back_to_windows_1252_and_lose_line_breaks() {
        assert_eq!("café", pim_header_decode(b"caf\xe9"));
        assert_eq!("€", pim_header_decode(b"\x80"));
        assert_eq!("café", pim_header_decode(b"=?utf-8?Q?caf=C3=A9?="));
        assert_eq!("a b", pim_header_decode(b"a\r\n b"));
    }
}
