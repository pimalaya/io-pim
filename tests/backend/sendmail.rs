//! What a sendmail crate would ship behind a `pim` feature: the
//! configuration request its layer asks the application, and the layer
//! serving `mail.submit`.

use crate::backend::TestError;
use io_free::{
    io::Io,
    process::{ProcessCommand, ProcessExec},
    vocab::{Request, Vocab, Yields},
};

use io_pim::{
    binding::PimFuture,
    error::PimError,
    mail::submit::{PimMailSubmitOutput, PimMailSubmitParams},
};

/// The program a sendmail backend runs, then its own arguments.
#[derive(Clone, Debug)]
pub struct SendmailPimConfig {
    /// The program then its arguments, such as `["msmtp", "-t"]`.
    pub command: Vec<String>,
}

/// Asks the configuration of a sendmail backend, by id.
pub enum SendmailPimConfigGet {}

impl Request for SendmailPimConfigGet {
    type Ask = String;
    type Reply<'a> = Option<SendmailPimConfig>;
}

/// The layer serving `mail.submit`: the configured program, the
/// envelope as arguments, the message on its standard input.
pub fn sendmail_pim_submit<'a, V>(
    io: Io<V>,
    backend: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>>
where
    V: Vocab + Yields<ProcessExec> + Yields<SendmailPimConfigGet> + 'static,
{
    Box::pin(async move {
        let config = io
            .ask::<SendmailPimConfigGet, _, _>(String::from(backend), |reply| reply)
            .await
            .ok_or_else(|| {
                let reason = format!("No sendmail configuration for {backend}");
                PimError::refused(TestError(reason))
            })?;

        let mut argv = config.command;
        argv.extend(["-f".into(), params.from.clone(), "--".into()]);
        argv.extend(params.rcpts.iter().cloned());

        let output = io
            .exec(ProcessCommand {
                argv,
                stdin: params.message.clone(),
            })
            .await;

        match output.status {
            Some(0) => Ok(PimMailSubmitOutput { copied: false }),
            _ => Err(PimError::failed(TestError("sendmail failed".into()))),
        }
    })
}
