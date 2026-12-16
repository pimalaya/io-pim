//! # Envelope
//!
//! The envelope listing capability, [`PimEnvelopeList`], the message
//! summary it lists, and how a binding holding raw messages reads one,
//! [`pim_envelope`], and pages them, [`pim_envelopes_page`].

use core::cmp::Reverse;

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
};

/// The envelopes of a mailbox, most recent first, unsupported by default:
/// page `page`, from 1, of `size` envelopes, every one without a size.
/// The mailbox is a name, an id or a role, as the backend reads it. With
/// `attachment`, each tells whether its message holds an attachment; a
/// backend telling it anyway ignores it.
#[allow(async_fn_in_trait)]
pub trait PimEnvelopeList<V> {
    /// Lists a page of envelopes.
    async fn envelope_list(
        &mut self,
        _io: Io<V>,
        _mailbox: &str,
        _page: u32,
        _size: Option<u32>,
        _attachment: bool,
    ) -> Result<PimEnvelopes> {
        Err(PimError::new(PimErrorCode::Unsupported, "envelope list"))
    }
}

/// A page of envelopes, whether a page follows, how many messages the
/// mailbox holds when the backend counts them, and the error of each
/// message that could not be read, by id when known.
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

/// Page `page`, from 1, of `size` of `envelopes` sorted by date, most
/// recent first (undated last, ties in their order), every one without a
/// size; and whether a page follows.
pub fn pim_envelopes_page(
    mut envelopes: Vec<PimEnvelope>,
    page: u32,
    size: Option<u32>,
) -> (Vec<PimEnvelope>, bool) {
    envelopes.sort_by_key(|envelope| Reverse(envelope.date));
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
