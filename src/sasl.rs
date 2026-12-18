//! # SASL
//!
//! A SASL mechanism and who authenticates as an application configures
//! them, [`PimSasl`], shared by every binding authenticating with SASL;
//! the password or token comes in clear when the session opens.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use io_sasl::{
    login::SaslLoginCreds, mechanism::Sasl, rfc4505::anonymous::SaslAnonymousCreds,
    rfc4616::plain::SaslPlainCreds, rfc5802::SaslScramCreds,
    rfc7628::oauthbearer::SaslOauthbearerCreds, xoauth2::SaslXoauth2Creds,
};
use secrecy::SecretString;

/// A SASL mechanism and who authenticates.
pub enum PimSasl {
    /// ANONYMOUS, with its trace message.
    Anonymous(Option<String>),
    /// LOGIN, as the user named.
    Login(String),
    /// PLAIN.
    Plain {
        /// The identity to act as.
        authzid: Option<String>,
        /// Who authenticates.
        authcid: String,
    },
    /// OAUTHBEARER, as the user named.
    Oauthbearer(String),
    /// XOAUTH2, as the user named.
    Xoauth2(String),
    /// SCRAM-SHA-256, as the user named.
    ScramSha256(String),
}

impl PimSasl {
    /// Who authenticates, none for ANONYMOUS.
    pub fn username(&self) -> Option<&str> {
        match self {
            Self::Anonymous(_) => None,
            Self::Plain { authcid: name, .. }
            | Self::Login(name)
            | Self::Oauthbearer(name)
            | Self::Xoauth2(name)
            | Self::ScramSha256(name) => Some(name),
        }
    }

    /// The credentials with the password or token `secret`, empty when
    /// none is given, `host` and `port` named in the OAUTHBEARER header;
    /// the SCRAM nonce is left for the session to draw.
    pub fn creds(&self, secret: Option<SecretString>, host: &str, port: u16) -> Sasl {
        let username = self.username().unwrap_or_default().to_string();
        let secret = secret.unwrap_or_else(|| SecretString::from(""));

        match self {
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
        }
    }
}
