//! # SASL
//!
//! A SASL mechanism and its credentials as an application configures
//! them, [`PimSasl`], shared by every binding authenticating with SASL,
//! its secret asked of the host when the binding opens a session.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use io_free::{io::Io, vocab::Yields};
use io_sasl::{
    login::SaslLoginCreds, mechanism::Sasl, rfc4505::anonymous::SaslAnonymousCreds,
    rfc4616::plain::SaslPlainCreds, rfc5802::SaslScramCreds,
    rfc7628::oauthbearer::SaslOauthbearerCreds, xoauth2::SaslXoauth2Creds,
};
use secrecy::SecretString;

use crate::{
    error::Result,
    secret::{PimSecretGet, PimSecretKey},
};

/// A SASL mechanism and its credentials, the secret named by its key.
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

    /// The credentials, the secret asked of the host ([`PimSecretGet`]),
    /// `host` and `port` named in the OAUTHBEARER header; the SCRAM nonce
    /// is left for the session to draw.
    pub async fn creds<V: Yields<PimSecretGet>>(
        &self,
        io: Io<V>,
        host: &str,
        port: u16,
    ) -> Result<Sasl> {
        let (username, secret) = match self.user() {
            Some(user) => {
                let secret = io.r#yield::<PimSecretGet, _, _>(user.secret, |secret| secret);
                (user.username.clone(), secret.await?)
            }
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
    /// The key of the password or token.
    pub secret: PimSecretKey,
}

#[cfg(test)]
mod tests {
    use core::{future::Future, pin::pin};

    use alloc::{string::String, vec, vec::Vec};

    use io_free::{
        buffer::ReadBuffer,
        io::Io,
        pump::{Pump, PumpState},
    };
    use io_sasl::mechanism::Sasl;
    use secrecy::{ExposeSecret, SecretString};

    use crate::{
        sasl::*,
        secret::{PimSecretKey, PimSecretOutput, PimSecretVocab, PimSecretYield},
    };

    /// Runs `coroutine`, answering each secret asked with `pass`, and
    /// returns its output with the keys asked.
    fn run<F: Future>(coroutine: F) -> (F::Output, Vec<PimSecretKey>) {
        let coroutine = pin!(coroutine);
        let mut pump = Pump::<PimSecretVocab, _, _>::new(coroutine, ReadBuffer::new(1, 1));
        let mut asked = Vec::new();

        let output = loop {
            match pump.resume() {
                PumpState::Yielded {
                    request: PimSecretYield::Get(key),
                    answer,
                } => {
                    asked.push(key);
                    let secret = SecretString::from("pass");
                    answer.reply(PimSecretOutput::Get(Ok(secret)));
                }
                PumpState::Yielded { .. } => panic!("credentials forget nothing"),
                PumpState::Complete(output) => break output,
            }
        };

        (output, asked)
    }

    #[test]
    fn the_credentials_ask_the_secret_of_their_key() {
        let user = PimSaslUser {
            username: String::from("me"),
            secret: PimSecretKey(7),
        };
        let sasl = PimSasl::Plain {
            authzid: None,
            user,
        };
        let (creds, asked) = run(sasl.creds(Io::<PimSecretVocab>::new(), "host", 143));

        let Ok(Sasl::Plain(creds)) = creds else {
            panic!("no PLAIN credentials");
        };
        assert_eq!("me", creds.authcid);
        assert_eq!("pass", creds.passwd.expose_secret());
        assert_eq!(vec![PimSecretKey(7)], asked);
    }

    #[test]
    fn anonymous_credentials_ask_no_secret() {
        let sasl = PimSasl::Anonymous(None);
        let (creds, asked) = run(sasl.creds(Io::<PimSecretVocab>::new(), "host", 143));
        assert!(matches!(creds, Ok(Sasl::Anonymous(_))));
        assert!(asked.is_empty());
    }
}
