//! # Envelope
//!
//! The envelope listing capability, [`PimEnvelopeList`], the message
//! summary it lists, and how a binding holding raw messages reads one,
//! [`pim_envelope`], and pages them, [`pim_envelopes_page`].

use alloc::{string::String, vec::Vec};

use chrono::{DateTime, FixedOffset, TimeZone};
use io_free::io::Io;
use mime::{
    header::marker::{DATE, FROM, IN_REPLY_TO, MESSAGE_ID, TO},
    tree::{body::MimeBodyNode, cst::MimeCst, entity::MimeEntity},
    value::address::{MimeAddressList, MimeMailbox},
};

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::{
        flag::PimFlag,
        header::{pim_header_decode, pim_message_id},
        part::{pim_media_type, pim_part_is_protocol, pim_part_marks_attachment},
    },
    session::PimBackend,
};

/// The envelopes of a mailbox, most recent first, unsupported by default.
#[allow(async_fn_in_trait)]
pub trait PimEnvelopeList<V>: PimBackend {
    /// Lists a page of envelopes.
    async fn envelope_list(
        &self,
        _io: Io<V>,
        _session: &mut Self::Session,
        _params: &PimEnvelopeListParams<'_>,
    ) -> Result<PimEnvelopes> {
        Err(PimError::new(PimErrorCode::Unsupported, "envelope list"))
    }
}

/// What an envelope listing asks: page `page`, from 1, of `size`
/// envelopes, every one without a size.
#[derive(Clone, Copy, Debug)]
pub struct PimEnvelopeListParams<'a> {
    /// The mailbox: a name, an id or a role, as the backend reads it.
    pub mailbox: &'a str,
    /// The page, from 1.
    pub page: u32,
    /// The envelopes per page, every one without a size.
    pub size: Option<u32>,
    /// Whether each envelope tells if its message holds an attachment; a
    /// backend telling it anyway ignores it.
    pub attachment: bool,
}

/// A page of envelopes, whether a page follows, how many messages the
/// mailbox holds when the backend counts them, and the error of each
/// message that could not be read, by id when known.
#[derive(Default)]
pub struct PimEnvelopes {
    /// The envelopes of the page.
    pub envelopes: Vec<PimEnvelope>,
    /// Whether a page follows.
    pub more: bool,
    /// How many messages the mailbox holds.
    pub total: Option<u64>,
    /// The error of each message that could not be read.
    pub errors: Vec<(Option<String>, PimError)>,
}

/// A message summary, enough to list it without its body.
#[derive(Default)]
pub struct PimEnvelope {
    /// The id the backend names the message by.
    pub id: String,
    /// The bare `Message-ID`.
    pub message_id: Option<String>,
    /// The bare ids of `In-Reply-To`.
    pub in_reply_to: Vec<String>,
    /// The flags, as [`pim_flags`](crate::mail::flag::pim_flags) keeps
    /// them.
    pub flags: Vec<PimFlag>,
    /// The decoded subject.
    pub subject: Option<String>,
    /// The senders.
    pub from: Vec<PimAddress>,
    /// The recipients.
    pub to: Vec<PimAddress>,
    /// The date the message was sent.
    pub date: Option<DateTime<FixedOffset>>,
    /// The size of the message, in octets.
    pub size: Option<u64>,
    /// Whether the message holds an attachment.
    pub has_attachment: Option<bool>,
}

/// An address and its display name.
pub struct PimAddress {
    /// The decoded display name.
    pub name: Option<String>,
    /// The address.
    pub email: String,
}

/// The envelope of a raw message, its id and flags left to the caller,
/// `None` when it holds no header field (RFC 5322 section 2.2). It tells
/// whether the message holds an attachment.
pub fn pim_envelope(raw: &[u8]) -> Option<PimEnvelope> {
    let message = MimeCst::parse(raw);
    let root = &message.root;
    let ftext =
        |name: &[u8]| !name.is_empty() && name.iter().all(|b| matches!(b, 33..=57 | 59..=126));

    if !root.header.fields().any(|field| ftext(field.name())) {
        return None;
    }

    let addresses = |list: Option<MimeAddressList>| {
        let Some(list) = list else {
            return Vec::new();
        };
        let address = |mailbox: &MimeMailbox| {
            let email = mailbox.address.clone().filter(|email| !email.is_empty())?;
            let name = mailbox.name.clone();
            Some(PimAddress { name, email })
        };
        list.mailboxes().filter_map(address).collect()
    };
    let ids = |ids: Option<Vec<String>>| {
        let ids = ids.unwrap_or_default();
        Vec::from_iter(ids.iter().filter_map(|id| pim_message_id(id)))
    };
    let date = root.header::<DATE>().filter(|date| date.is_valid());
    let date = date.and_then(|date| {
        let offset = FixedOffset::east_opt(i32::from(date.offset) * 60)?;
        offset.timestamp_opt(date.to_unix_seconds(), 0).single()
    });
    let subject = root
        .header
        .get("Subject")
        .map(|field| String::from(pim_header_decode(field.value()).trim()));

    Some(PimEnvelope {
        message_id: ids(root.header::<MESSAGE_ID>()).into_iter().next(),
        in_reply_to: ids(root.header::<IN_REPLY_TO>()),
        subject: subject.filter(|subject| !subject.is_empty()),
        from: addresses(root.header::<FROM>()),
        to: addresses(root.header::<TO>()),
        date,
        size: Some(raw.len() as u64),
        has_attachment: Some(has_attachment(root, false)),
        ..Default::default()
    })
}

/// Page `page`, from 1, of `size` of `envelopes` in their order, every
/// one without a size; and whether a page follows.
pub fn pim_envelopes_page(
    envelopes: Vec<PimEnvelope>,
    page: u32,
    size: Option<u32>,
) -> (Vec<PimEnvelope>, bool) {
    let Some(size) = size else {
        return (envelopes, false);
    };

    let page = page.max(1);
    let more = u64::from(page) * u64::from(size) < envelopes.len() as u64;
    let skip = (page - 1) as usize * size as usize;
    let kept = envelopes.into_iter().skip(skip).take(size as usize);
    (kept.collect(), more)
}

/// Whether a part, or a leaf under it, marks its message as holding an
/// attachment, an attached message being a leaf.
fn has_attachment(part: &MimeEntity, protocol: bool) -> bool {
    let mime = match part.header.get("Content-Type") {
        Some(field) => {
            let value = String::from_utf8_lossy(field.value());
            let media = value.split(';').next().unwrap_or_default();
            let (kind, subtype) = media.split_once('/').unwrap_or_default();
            pim_media_type(kind.trim().as_bytes(), subtype.trim().as_bytes())
        }
        None => match &part.body {
            MimeBodyNode::Message(_) => String::from("message/rfc822"),
            MimeBodyNode::Unparsed(unparsed) if unparsed.digest => String::from("message/rfc822"),
            _ => String::from("text/plain"),
        },
    };

    let MimeBodyNode::Multipart(multipart) = &part.body else {
        let disposition = part.disposition().map(|disposition| disposition.kind);
        let content_id = part.header.get("Content-ID").is_some_and(|field| {
            let id = String::from_utf8_lossy(field.value());
            let id = id.trim().strip_prefix('<').unwrap_or(id.trim());
            !id.strip_suffix('>').unwrap_or(id).trim().is_empty()
        });
        let disposition = disposition.as_deref().map(str::as_bytes);
        return pim_part_marks_attachment(&mime, disposition, content_id, protocol);
    };

    let subtype = mime.strip_prefix("multipart/").unwrap_or_default();
    let mut parts = multipart.parts.iter().enumerate();
    parts.any(|(index, part)| {
        let protocol = pim_part_is_protocol(subtype.as_bytes(), index + 1);
        has_attachment(&part.entity, protocol)
    })
}

#[cfg(test)]
mod tests {
    use alloc::{string::ToString, vec, vec::Vec};

    use crate::mail::envelope::*;

    #[test]
    fn a_message_holding_no_header_field_has_no_envelope() {
        assert!(pim_envelope(b"").is_none());
        assert!(pim_envelope(b"\r\nbody only\r\n").is_none());
    }

    #[test]
    fn an_envelope_reads_ids_addresses_date_and_size() {
        let raw = b"Message-ID: <m@x>\r\n\
            In-Reply-To: <a@x> <b@x>\r\n\
            Subject:  =?utf-8?Q?caf=C3=A9?=  \r\n\
            From: =?utf-8?Q?B=C3=A9a?= <bea@x>, <>\r\n\
            To: one@x, Two <two@x>\r\n\
            Date: Tue, 1 Jul 2003 10:52:37 +0200\r\n\
            \r\n\
            body\r\n";
        let envelope = pim_envelope(raw).unwrap();

        assert_eq!(Some("m@x".to_string()), envelope.message_id);
        assert_eq!(vec!["a@x", "b@x"], envelope.in_reply_to);
        assert_eq!(Some("café".to_string()), envelope.subject);
        let from = Vec::from_iter(envelope.from.iter().map(|a| (a.name.as_deref(), &*a.email)));
        assert_eq!(vec![(Some("Béa"), "bea@x")], from);
        let to = Vec::from_iter(envelope.to.iter().map(|a| (a.name.as_deref(), &*a.email)));
        assert_eq!(vec![(None, "one@x"), (Some("Two"), "two@x")], to);
        let date = envelope.date.unwrap().to_rfc3339();
        assert_eq!("2003-07-01T10:52:37+02:00", date);
        assert_eq!(Some(raw.len() as u64), envelope.size);
        assert_eq!(Some(false), envelope.has_attachment);
        assert!(envelope.id.is_empty() && envelope.flags.is_empty());
    }

    #[test]
    fn a_blank_subject_and_a_bad_date_read_as_none() {
        let envelope = pim_envelope(b"Subject:   \r\nDate: someday\r\n\r\n").unwrap();
        assert_eq!(None, envelope.subject);
        assert_eq!(None, envelope.date);
    }

    #[test]
    fn an_attachment_is_a_leaf_neither_inline_nor_a_signature() {
        let attached = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n\
            --b\r\nContent-Type: text/plain\r\n\r\nhi\r\n\
            --b\r\nContent-Type: application/pdf\r\n\r\n%PDF\r\n\
            --b--\r\n";
        let signed = b"Content-Type: multipart/signed; boundary=b\r\n\r\n\
            --b\r\nContent-Type: text/plain\r\n\r\nhi\r\n\
            --b\r\nContent-Type: application/pgp-signature\r\n\r\nsig\r\n\
            --b--\r\n";
        let inline = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n\
            --b\r\nContent-Type: image/png\r\nContent-Disposition: inline\r\n\r\npng\r\n\
            --b--\r\n";
        let attachment = |raw: &[u8]| pim_envelope(raw).unwrap().has_attachment;

        assert_eq!(Some(true), attachment(attached));
        assert_eq!(Some(false), attachment(signed));
        assert_eq!(Some(false), attachment(inline));
    }

    #[test]
    fn a_page_counts_from_one_and_tells_whether_one_follows() {
        let envelopes = || {
            let ids = ["1", "2", "3", "4", "5"];
            Vec::from_iter(ids.map(|id| PimEnvelope {
                id: id.to_string(),
                ..Default::default()
            }))
        };
        let page = |page, size| {
            let (kept, more) = pim_envelopes_page(envelopes(), page, size);
            (
                Vec::from_iter(kept.into_iter().map(|e| e.id)).join(","),
                more,
            )
        };

        assert_eq!(("1,2,3,4,5".into(), false), page(3, None));
        assert_eq!(("1,2".into(), true), page(0, Some(2)));
        assert_eq!(("1,2".into(), true), page(1, Some(2)));
        assert_eq!(("3,4".into(), true), page(2, Some(2)));
        assert_eq!(("5".into(), false), page(3, Some(2)));
        assert_eq!((String::new(), false), page(4, Some(2)));
        assert_eq!(("1,2,3,4,5".into(), false), page(1, Some(5)));
    }
}
