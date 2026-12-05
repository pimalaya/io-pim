//! What io-smtp would ship behind a `pim` feature: the configuration and
//! session requests its layer asks the application, and the layer
//! serving `mail.submit`.

use std::borrow::Cow;

use crate::backend::TestError;
use io_free::{
    io::Io,
    net::Handle,
    process::ProcessExec,
    vocab::{Request, Vocab, Yields},
};

use io_pim::{
    binding::PimFuture,
    error::PimError,
    mail::submit::{PimMailSubmitOutput, PimMailSubmitParams},
    secret::{PimSecret, pim_secret_resolve},
};
use io_sasl::{mechanism::Sasl, rfc4616::plain::SaslPlainCreds};
use io_smtp::{
    coroutine::SmtpSessionIo,
    message::smtp_message_send,
    rfc5321::{
        SmtpEhloDomain, SmtpForwardPath, SmtpMailbox, SmtpReversePath, quit::smtp_quit,
        rset::smtp_rset,
    },
    session::{SmtpSessionOpenOptions, SmtpSessionTransport, smtp_session_open},
};

/// What the SMTP layer needs to open a session, built by the
/// application from its own configuration block.
#[derive(Clone, Debug)]
pub struct SmtpPimConfig {
    /// Where the server listens.
    pub transport: SmtpSessionTransport,
    /// The domain the client greets with.
    pub domain: String,
    /// The login, authenticating with PLAIN when set.
    pub login: Option<String>,
    /// The password, unresolved.
    pub password: Option<PimSecret>,
}

/// Asks the configuration of an SMTP backend, by id.
pub enum SmtpPimConfigGet {}

impl Request for SmtpPimConfigGet {
    type Ask = String;
    type Reply<'a> = Option<SmtpPimConfig>;
}

/// An open, authenticated SMTP session.
#[derive(Clone, Debug)]
pub struct SmtpPimSession {
    /// The stream it runs on.
    pub handle: Handle,
    /// What the server announced after authentication.
    pub capabilities: Vec<Cow<'static, str>>,
}

/// Takes an open session of an SMTP backend from the application, by
/// id, if it keeps one.
pub enum SmtpPimSessionTake {}

impl Request for SmtpPimSessionTake {
    type Ask = String;
    type Reply<'a> = Option<SmtpPimSession>;
}

/// Gives an open session back to the application, which keeps it or
/// closes it.
pub enum SmtpPimSessionPut {}

impl Request for SmtpPimSessionPut {
    type Ask = (String, SmtpPimSession);
    type Reply<'a> = ();
}

/// What the SMTP layer consumes.
pub trait SmtpPimIo:
    Vocab
    + SmtpSessionIo
    + Yields<io_free::net::NetClose>
    + Yields<ProcessExec>
    + Yields<SmtpPimConfigGet>
    + Yields<SmtpPimSessionTake>
    + Yields<SmtpPimSessionPut>
{
}

impl<V> SmtpPimIo for V where
    V: Vocab
        + SmtpSessionIo
        + Yields<io_free::net::NetClose>
        + Yields<ProcessExec>
        + Yields<SmtpPimConfigGet>
        + Yields<SmtpPimSessionTake>
        + Yields<SmtpPimSessionPut>
{
}

/// The layer serving `mail.submit`.
pub fn smtp_pim_submit<'a, V: SmtpPimIo + 'static>(
    io: Io<V>,
    backend: &'a str,
    params: &'a PimMailSubmitParams,
) -> PimFuture<'a, Result<PimMailSubmitOutput, PimError>> {
    Box::pin(async move {
        let refused = PimError::refused;

        let from = SmtpMailbox::try_from(params.from.as_str()).map_err(refused)?;
        let from = SmtpReversePath::SmtpMailbox(from);
        let mut to = Vec::new();
        for rcpt in &params.rcpts {
            let rcpt = SmtpMailbox::try_from(rcpt.as_str()).map_err(refused)?;
            to.push(SmtpForwardPath(rcpt));
        }

        let session = smtp_pim_session(io, backend).await?;
        let opts = Default::default();
        let sent = smtp_message_send(io, session.handle, &from, &to, &params.message, &opts).await;

        if let Err(err) = sent {
            let _ = io.close(session.handle).await;
            return Err(PimError::failed(err));
        }

        let put = (String::from(backend), session);
        io.ask::<SmtpPimSessionPut, _, _>(put, |reply| reply).await;

        Ok(PimMailSubmitOutput { copied: false })
    })
}

/// Takes the application's session of `backend` if it still answers a
/// `RSET`, else opens one from its configuration.
///
/// A kept session failing its `RSET` is closed and reopened: nothing was
/// handed over on it yet.
async fn smtp_pim_session<V: SmtpPimIo>(
    io: Io<V>,
    backend: &str,
) -> Result<SmtpPimSession, PimError> {
    let kept = io
        .ask::<SmtpPimSessionTake, _, _>(String::from(backend), |reply| reply)
        .await;

    if let Some(session) = kept {
        match smtp_rset(io, session.handle).await {
            Ok(()) => return Ok(session),
            Err(_) => {
                let _ = io.close(session.handle).await;
            }
        }
    }

    let config = io
        .ask::<SmtpPimConfigGet, _, _>(String::from(backend), |reply| reply)
        .await
        .ok_or_else(|| {
            PimError::refused(TestError(format!("No SMTP configuration for {backend}")))
        })?;

    let sasl = match (config.login, config.password) {
        (Some(authcid), Some(password)) => Some(Sasl::from(SaslPlainCreds {
            authzid: None,
            authcid,
            passwd: pim_secret_resolve(io, &password)
                .await
                .map_err(PimError::refused)?
                .into(),
        })),
        _ => None,
    };

    let domain = SmtpEhloDomain::try_from(config.domain.as_str()).map_err(PimError::refused)?;
    let opts = SmtpSessionOpenOptions::default();

    let (handle, data) = smtp_session_open(io, &config.transport, &domain, sasl, &opts)
        .await
        .map_err(PimError::failed)?;

    Ok(SmtpPimSession {
        handle,
        capabilities: data.capabilities,
    })
}

/// Ends a session the application stops keeping.
pub async fn smtp_pim_session_close<V: SmtpPimIo>(io: Io<V>, session: SmtpPimSession) {
    let _ = smtp_quit(io, session.handle).await;
    let _ = io.close(session.handle).await;
}
