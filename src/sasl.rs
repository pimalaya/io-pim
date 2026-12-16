//! # SASL
//!
//! A SASL mechanism and its credentials as an application configures
//! them, [`PimSasl`], shared by every binding authenticating with SASL,
//! its secret resolved when the binding opens a session.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use io_free::{io::Io, vocab::Yields};
use io_process::ProcessExec;
use io_sasl::{
    login::SaslLoginCreds, mechanism::Sasl, rfc4505::anonymous::SaslAnonymousCreds,
    rfc4616::plain::SaslPlainCreds, rfc5802::SaslScramCreds,
    rfc7628::oauthbearer::SaslOauthbearerCreds, xoauth2::SaslXoauth2Creds,
};
use secrecy::SecretString;

use crate::{error::Result, secret::PimSecret};

/// A SASL mechanism and its credentials, the secret unresolved.
pub enum PimSasl {
    /// ANONYMOUS, with its trace message.
    Anonymous(Option<String>),
    /// LOGIN.
    Login(PimSaslUser),
    /// PLAIN, with its authorization identity.
    Plain {
        /// The identity to act as.
        authzid: Option<String>,
        /// Who authenticates.
        user: PimSaslUser,
    },
    /// OAUTHBEARER.
    Oauthbearer(PimSaslUser),
    /// XOAUTH2.
    Xoauth2(PimSaslUser),
    /// SCRAM-SHA-256.
    ScramSha256(PimSaslUser),
}

impl PimSasl {
    /// Who authenticates, none for ANONYMOUS.
    pub fn user(&self) -> Option<&PimSaslUser> {
        match self {
            Self::Anonymous(_) => None,
            Self::Login(user)
            | Self::Plain { user, .. }
            | Self::Oauthbearer(user)
            | Self::Xoauth2(user)
            | Self::ScramSha256(user) => Some(user),
        }
    }

    /// The credentials, the secret resolved, `host` and `port` named in
    /// the OAUTHBEARER header; the SCRAM nonce is left for the session to
    /// draw.
    pub async fn creds<V: Yields<ProcessExec>>(
        &self,
        io: Io<V>,
        host: &str,
        port: u16,
    ) -> Result<Sasl> {
        let (username, secret) = match self.user() {
            Some(user) => (user.username.clone(), user.secret.get(io).await?),
            None => (String::new(), SecretString::from("")),
        };

        Ok(match self {
            Self::Anonymous(message) => Sasl::Anonymous(SaslAnonymousCreds {
                message: message.clone(),
            }),
            Self::Login(_) => Sasl::Login(SaslLoginCreds {
                username,
                password: secret,
            }),
            Self::Plain { authzid, .. } => Sasl::Plain(SaslPlainCreds {
                authzid: authzid.clone(),
                authcid: username,
                passwd: secret,
            }),
            Self::Oauthbearer(_) => Sasl::Oauthbearer(SaslOauthbearerCreds {
                username,
                host: host.to_string(),
                port,
                token: secret,
            }),
            Self::Xoauth2(_) => Sasl::Xoauth2(SaslXoauth2Creds {
                username,
                token: secret,
            }),
            Self::ScramSha256(_) => Sasl::ScramSha256(SaslScramCreds {
                username,
                password: secret,
                nonce: Vec::new(),
                channel_binding: Default::default(),
            }),
        })
    }
}

/// Who authenticates, and the password or token proving it.
pub struct PimSaslUser {
    /// The user name.
    pub username: String,
    /// The password or token.
    pub secret: PimSecret,
}
