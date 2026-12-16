//! # Part
//!
//! How every binding tells whether a message holds an attachment, part
//! by part: the media type of a part, whether it marks the message, and
//! whether it belongs to the protocol of its multipart.

use core::str;

use alloc::{format, string::String};

/// A media type read off the wire, lowercased, `text/plain` when either
/// half is no RFC 2045 token.
pub fn pim_media_type(kind: &[u8], subtype: &[u8]) -> String {
    let token = |value: &[u8]| {
        let special = |byte: &u8| b"()<>@,;:\\\"/[]?=".contains(byte);
        !value.is_empty() && value.iter().all(|b| b.is_ascii_graphic() && !special(b))
    };
    if !token(kind) || !token(subtype) {
        return String::from("text/plain");
    }
    let (kind, subtype) = (str::from_utf8(kind), str::from_utf8(subtype));
    format!(
        "{}/{}",
        kind.unwrap_or_default(),
        subtype.unwrap_or_default()
    )
    .to_ascii_lowercase()
}

/// Whether a leaf part marks its message as holding an attachment: a
/// disposition other than `inline`; without one, a type neither text nor
/// multipart and no `Content-ID`; never a protocol part (RFC 1847).
pub fn pim_part_marks_attachment(
    mime: &str,
    disposition: Option<&[u8]>,
    content_id: bool,
    protocol: bool,
) -> bool {
    match disposition {
        _ if protocol => false,
        Some(kind) if !kind.is_empty() => !kind.eq_ignore_ascii_case(b"inline"),
        _ => !mime.starts_with("text/") && !mime.starts_with("multipart/") && !content_id,
    }
}

/// Whether child `position`, from 1, of a `subtype` multipart is a
/// protocol part: a signature, or any part of an encrypted message.
///
/// Refs: <https://datatracker.ietf.org/doc/html/rfc1847#section-2>
pub fn pim_part_is_protocol(subtype: &[u8], position: usize) -> bool {
    subtype.eq_ignore_ascii_case(b"encrypted")
        || (subtype.eq_ignore_ascii_case(b"signed") && position > 1)
}

#[cfg(test)]
mod tests {
    use crate::mail::part::*;

    #[test]
    fn a_media_type_off_the_wire_is_lowered_or_plain_text() {
        assert_eq!("image/png", pim_media_type(b"IMAGE", b"Png"));
        assert_eq!("text/plain", pim_media_type(b"", b"png"));
        assert_eq!("text/plain", pim_media_type(b"image", b"p ng"));
        assert_eq!("text/plain", pim_media_type(b"image", b"p/ng"));
    }

    #[test]
    fn a_leaf_marks_an_attachment_by_disposition_else_type() {
        let marks = pim_part_marks_attachment;
        assert!(marks("text/plain", Some(b"attachment"), false, false));
        assert!(!marks("application/pdf", Some(b"INLINE"), false, false));
        assert!(marks("application/pdf", Some(b""), false, false));
        assert!(marks("application/pdf", None, false, false));
        assert!(!marks("image/png", None, true, false));
        assert!(!marks("text/html", None, false, false));
        assert!(!marks("application/pdf", Some(b"attachment"), false, true));
    }

    #[test]
    fn a_protocol_part_is_a_signature_or_any_encrypted_part() {
        assert!(!pim_part_is_protocol(b"signed", 1));
        assert!(pim_part_is_protocol(b"Signed", 2));
        assert!(pim_part_is_protocol(b"encrypted", 1));
        assert!(!pim_part_is_protocol(b"mixed", 2));
    }
}
