//! # Send
//!
//! Sending a message through the backends of an application: submitting
//! it, and filing its copy through the backend that submitted it when
//! that one states `mail.submit.copy`, else through a backend stating
//! `mail.message.add` once sent (pimdir STORAGE.md, Annex B.2).
//!
//! A send asks capabilities, not roles: one backend may state several,
//! as JMAP submits and adds alike. The backends come in the
//! application's order of preference, which decides between two stating
//! the same capability.

use core::{error::Error, fmt};

use alloc::{string::String, vec::Vec};

use log::debug;

use crate::{
    capability::{MAIL_MESSAGE_ADD, MAIL_SUBMIT, MAIL_SUBMIT_COPY, PimCapability},
    error::PimError,
    mail::{
        message_add::PimMailMessageAddParams,
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
    pim::Pim,
};

/// The message to send, its envelope and the copy asked of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailSendParams<'a> {
    /// The envelope sender.
    pub from: String,
    /// The envelope recipients.
    pub rcpts: Vec<String>,
    /// The message bytes, its `Bcc` field kept: the backend removes it
    /// from what it transmits.
    pub message: &'a [u8],
    /// The copy to file once sent, if any.
    pub copy: Option<PimMailSendCopy>,
}

/// Where the copy of a sent message belongs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailSendCopy {
    /// The collection receiving the copy.
    pub collection: String,
    /// The flags a copy added after the send starts with, `\Seen` as a
    /// rule.
    pub flags: Vec<String>,
}

/// What became of a sent message's copy.
#[derive(Clone, Debug)]
pub enum PimMailSendOutput {
    /// The message was sent, no copy asked.
    Sent,
    /// The message was sent and its copy filed, under the id the backend
    /// named, if any.
    Filed(Option<String>),
    /// The message was sent, but filing its copy failed.
    Unfiled(PimError),
}

/// A capability a send needs that none of its backends states.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PimMailSendMissing {
    /// The capability no backend states.
    pub capability: PimCapability,
}

/// Checks that `backends` state what sending `params` needs, before any
/// I/O.
///
/// A send needs `mail.submit` of one backend; a copy needs
/// `mail.submit.copy` of a backend stating `mail.submit` as well, or
/// else `mail.message.add` of any, which the failure names.
pub fn pim_mail_send_check<B: Pim>(
    backends: &[B],
    params: &PimMailSendParams<'_>,
) -> Result<(), PimMailSendMissing> {
    let copy = params.copy.is_some();

    let Some((_, files)) = submitter(backends, copy) else {
        return Err(PimMailSendMissing {
            capability: MAIL_SUBMIT,
        });
    };

    if copy && !files && adder(backends).is_none() {
        return Err(PimMailSendMissing {
            capability: MAIL_MESSAGE_ADD,
        });
    }

    Ok(())
}

/// Sends `params` through `backends`, in the application's order of
/// preference.
///
/// A copy asked, the first backend stating both `mail.submit` and
/// `mail.submit.copy` submits and files it; otherwise the first stating
/// `mail.submit` submits, and the first stating `mail.message.add` adds
/// the copy once sent. Fails only when the submission fails, with
/// [`PimError::Unsupported`] when no backend submits: a message sent
/// whose copy could not be filed is [`PimMailSendOutput::Unfiled`],
/// never to be sent again.
pub async fn pim_mail_send<B: Pim>(
    backends: &mut [B],
    params: &PimMailSendParams<'_>,
) -> Result<PimMailSendOutput, PimError> {
    let Some((sender, files)) = submitter(backends, params.copy.is_some()) else {
        return Err(PimError::Unsupported);
    };

    let submit = PimMailSubmitParams {
        from: params.from.clone(),
        rcpts: params.rcpts.clone(),
        message: params.message,
        copy: match (&params.copy, files) {
            (Some(copy), true) => Some(copy.collection.clone()),
            _ => None,
        },
    };

    debug!("submit message");
    let PimMailSubmitOutput { copy_id } = backends[sender].mail_submit(&submit).await?;

    let Some(copy) = &params.copy else {
        return Ok(PimMailSendOutput::Sent);
    };

    if files {
        return Ok(PimMailSendOutput::Filed(copy_id));
    }

    let Some(store) = adder(backends) else {
        return Ok(PimMailSendOutput::Unfiled(PimError::Unsupported));
    };

    let add = PimMailMessageAddParams {
        collection: copy.collection.clone(),
        message: params.message,
        flags: copy.flags.clone(),
    };

    debug!("add copy of sent message");
    match backends[store].mail_message_add(&add).await {
        Ok(added) => Ok(PimMailSendOutput::Filed(added.id)),
        Err(err) => Ok(PimMailSendOutput::Unfiled(err)),
    }
}

/// The backend submitting a send and whether it files the copy itself:
/// with `copy`, the first stating `mail.submit.copy` beside
/// `mail.submit`, else the first stating `mail.submit`.
fn submitter<B: Pim>(backends: &[B], copy: bool) -> Option<(usize, bool)> {
    let states = |backend: &B, capability| backend.capabilities().contains(&capability);
    let submits = |backend: &B| states(backend, MAIL_SUBMIT);

    if copy
        && let Some(i) = backends
            .iter()
            .position(|backend| submits(backend) && states(backend, MAIL_SUBMIT_COPY))
    {
        return Some((i, true));
    }

    backends.iter().position(submits).map(|i| (i, false))
}

/// The first backend stating `mail.message.add`.
fn adder<B: Pim>(backends: &[B]) -> Option<usize> {
    backends
        .iter()
        .position(|backend| backend.capabilities().contains(&MAIL_MESSAGE_ADD))
}

impl fmt::Display for PimMailSendMissing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No backend states {}", self.capability)
    }
}

impl Error for PimMailSendMissing {}
