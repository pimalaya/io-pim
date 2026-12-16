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
