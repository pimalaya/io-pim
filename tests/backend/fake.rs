//! Backends standing in for those not on the flat io-free model yet,
//! each running a program the host records, so that a test sees which
//! one acted.

use crate::backend::TestError;
use io_free::{
    io::Io,
    process::{ProcessCommand, ProcessExec},
    vocab::{Vocab, Yields},
};

use io_pim::{
    binding::PimFuture,
    error::PimError,
    mail::{
        add::PimMailAddParams,
        submit::{PimMailSubmitOutput, PimMailSubmitParams},
    },
};

/// A backend filing its own copy, as Gmail and Microsoft Graph do.
pub fn gmail_submit<'a, V: Vocab + Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _backend: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        io.exec(ProcessCommand {
            argv: vec!["gmail-send".into()],
            stdin: params.message.clone(),
        })
        .await;

        Ok(PimMailSubmitOutput { copied: true })
    })
}

/// A backend whose session states no submission, as a JMAP server
/// without `urn:ietf:params:jmap:submission`: no I/O, unsupported.
pub fn jmap_submit<'a, V: 'static>(
    _io: Io<V>,
    _backend: &'a str,
    _params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async { Err(PimError::Unsupported) })
}

/// A backend failing after it acted: whether the message left is
/// unknown.
pub fn broken_submit<'a, V: Vocab + Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _backend: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        io.exec(ProcessCommand {
            argv: vec!["broken-send".into()],
            stdin: params.message.clone(),
        })
        .await;

        Err(PimError::failed(TestError(
            "Connection reset after DATA".into(),
        )))
    })
}

/// A store adding messages, standing in for IMAP, refusing the
/// collection `Missing`.
pub fn store_add<'a, V: Vocab + Yields<ProcessExec> + 'static>(
    io: Io<V>,
    _backend: &'a str,
    params: &'a PimMailAddParams,
) -> PimFuture<'a, Result<(), PimError>> {
    Box::pin(async move {
        let mut argv = vec!["store".into(), params.collection.clone()];
        argv.extend(params.flags.iter().cloned());

        let output = io
            .exec(ProcessCommand {
                argv,
                stdin: params.message.clone(),
            })
            .await;

        match output.status {
            Some(0) => Ok(()),
            _ => Err(PimError::refused(TestError(format!(
                "No collection {}",
                params.collection
            )))),
        }
    })
}
