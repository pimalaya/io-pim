//! # Header
//!
//! How every binding reads a header value: the text of its bytes and the
//! bare id of a `Message-ID`.

use core::str;

use alloc::string::{String, ToString};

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
