//! # Send
//!
//! Sending a message: submitting it, then filing its copy unless the
//! backend did.

use alloc::{string::String, vec};

use io_free::{io::Io, vocab::Vocab};

use crate::{
    error::PimError,
    mail::{
        PimMailSendIo,
        add::{PimMailAdd, PimMailAddParams},
        submit::{PimMailSubmit, PimMailSubmitParams},
    },
};

/// What became of the copy of a sent message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PimMailSendCopy {
    /// No copy was asked.
    NotAsked,
    /// The copy is in its collection, filed by the backend or added
    /// after.
    Filed,
    /// The message was sent, but adding its copy failed.
    Unfiled(PimError),
}

/// Submits `params`, then adds the copy it asks for to its collection,
/// flagged seen, unless the backend filed it.
///
/// Fails only when the submission fails: a message sent whose copy
/// could not be added is a success reporting [`PimMailSendCopy::Unfiled`],
/// never to be sent again.
pub async fn pim_mail_send<V: Vocab + PimMailSendIo>(
    io: Io<V>,
    params: PimMailSubmitParams,
) -> Result<PimMailSendCopy, PimError> {
    let copy = params
        .copy
        .clone()
        .map(|collection| (collection, params.message.clone()));

    let submitted = io.ask::<PimMailSubmit, _, _>(params, |reply| reply).await?;

    let Some((collection, message)) = copy else {
        return Ok(PimMailSendCopy::NotAsked);
    };

    if submitted.copied {
        return Ok(PimMailSendCopy::Filed);
    }

    let add = PimMailAddParams {
        collection,
        message,
        flags: vec![String::from("\\Seen")],
    };

    match io.ask::<PimMailAdd, _, _>(add, |reply| reply).await {
        Ok(()) => Ok(PimMailSendCopy::Filed),
        Err(err) => Ok(PimMailSendCopy::Unfiled(err)),
    }
}
