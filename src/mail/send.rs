//! # Send
//!
//! Sending a message: submitting it through a sender, and filing its
//! copy through the sender when it states `mail.submit.copy`, else
//! through a store once sent (pimdir STORAGE.md, Annex B.2).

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
pub struct PimMailSendParams {
    /// The envelope sender.
    pub from: String,
    /// The envelope recipients.
    pub rcpts: Vec<String>,
    /// The message bytes, its `Bcc` field kept: the backend removes it.
    pub message: Vec<u8>,
    /// The copy to file once sent, if any.
    pub copy: Option<PimMailSendCopy>,
}

/// Where the copy of a sent message belongs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimMailSendCopy {
    /// The collection receiving the copy.
    pub collection: String,
    /// The flags a copy added by the store starts with, `\Seen` as a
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

/// A capability a send needs that its backend does not state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PimMailSendMissing {
    /// The backend lacking it.
    pub role: PimMailSendRole,
    /// The capability it lacks.
    pub capability: PimCapability,
}

/// The backend a send asks a capability of.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PimMailSendRole {
    /// The backend submitting the message.
    Sender,
    /// The backend adding the copy when the sender does not file it.
    Store,
}

/// Checks that `sender` and `store` state what sending `params` needs,
/// before any I/O.
///
/// A send needs `mail.submit` of the sender; a copy needs
/// `mail.submit.copy` of the sender, or else `mail.message.add` of the
/// store, which the failure names.
pub fn pim_mail_send_check(
    sender: &impl Pim,
    store: &impl Pim,
    params: &PimMailSendParams,
) -> Result<(), PimMailSendMissing> {
    let sender_states = |capability| sender.capabilities().contains(&capability);
    let store_states = |capability| store.capabilities().contains(&capability);

    if !sender_states(MAIL_SUBMIT) {
        return Err(PimMailSendMissing {
            role: PimMailSendRole::Sender,
            capability: MAIL_SUBMIT,
        });
    }

    if params.copy.is_some() && !sender_states(MAIL_SUBMIT_COPY) && !store_states(MAIL_MESSAGE_ADD)
    {
        return Err(PimMailSendMissing {
            role: PimMailSendRole::Store,
            capability: MAIL_MESSAGE_ADD,
        });
    }

    Ok(())
}

/// Sends `params` through `sender`, filing its copy through `sender`
/// when it states `mail.submit.copy`, else through `store` once sent.
///
/// Fails only when the submission fails: a message sent whose copy
/// could not be filed is [`PimMailSendOutput::Unfiled`], never to be
/// sent again.
pub async fn pim_mail_send(
    sender: &mut impl Pim,
    store: &mut impl Pim,
    params: &PimMailSendParams,
) -> Result<PimMailSendOutput, PimError> {
    let sender_files = sender.capabilities().contains(&MAIL_SUBMIT_COPY);

    let submit = PimMailSubmitParams {
        from: params.from.clone(),
        rcpts: params.rcpts.clone(),
        message: params.message.clone(),
        copy: match (&params.copy, sender_files) {
            (Some(copy), true) => Some(copy.collection.clone()),
            _ => None,
        },
    };

    debug!("submit message");
    let PimMailSubmitOutput { copy_id } = sender.mail_submit(&submit).await?;

    let Some(copy) = &params.copy else {
        return Ok(PimMailSendOutput::Sent);
    };

    if sender_files {
        return Ok(PimMailSendOutput::Filed(copy_id));
    }

    let add = PimMailMessageAddParams {
        collection: copy.collection.clone(),
        message: submit.message,
        flags: copy.flags.clone(),
    };

    debug!("add copy of sent message");
    match store.mail_message_add(&add).await {
        Ok(added) => Ok(PimMailSendOutput::Filed(added.id)),
        Err(err) => Ok(PimMailSendOutput::Unfiled(err)),
    }
}

impl fmt::Display for PimMailSendMissing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let role = match self.role {
            PimMailSendRole::Sender => "sender",
            PimMailSendRole::Store => "store",
        };

        write!(f, "The {role} does not state {}", self.capability)
    }
}

impl Error for PimMailSendMissing {}
