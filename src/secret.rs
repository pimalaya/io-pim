//! # Secrets
//!
//! A credential resolved by the backend using it, when it opens a
//! session, through a source yielding only I/O requests: [`raw`] holds
//! the secret, [`command`] runs a program printing it, and [`memo`]
//! runs that program once for every backend naming it.
//!
//! An application declares the sources it supports as one enum with
//! [`pim_secret!`](crate::pim_secret); a backend is generic over it.

pub mod command;
#[cfg(feature = "std")]
pub mod memo;
pub mod raw;

use core::{error::Error, fmt, future::Future};

use alloc::{string::String, vec::Vec};

use io_free::io::Io;
use secrecy::SecretString;

/// A source of a secret, resolved over the vocabulary `V` of the backend
/// holding it.
pub trait PimSecret<V>: Send + Sync {
    /// Resolves the secret.
    fn get(&self, io: Io<V>) -> impl Future<Output = Result<SecretString, PimSecretError>> + Send;

    /// Forgets a value the source keeps, once the backend saw it refused,
    /// so that the next [`PimSecret::get`] resolves it again.
    fn forget(&self) {}
}

/// Declares an application's enum of secret sources and implements
/// [`PimSecret`] for it over any vocabulary its sources accept.
///
/// ```ignore
/// use io_pim::pim_secret;
///
/// pim_secret! {
///     pub enum AppSecret {
///         Raw(PimSecretRaw),
///         Command(PimSecretMemoCommand),
///     }
/// }
/// ```
#[macro_export]
macro_rules! pim_secret {
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident {
            $($(#[$variant_attr:meta])* $variant:ident($ty:ty)),* $(,)?
        }
    ) => {
        $(#[$attr])*
        $vis enum $name {
            $($(#[$variant_attr])* $variant($ty)),*
        }

        impl<V> $crate::secret::PimSecret<V> for $name
        where
            $($ty: $crate::secret::PimSecret<V>,)*
        {
            async fn get(
                &self,
                io: $crate::secret::__private::Io<V>,
            ) -> ::core::result::Result<$crate::secret::__private::SecretString, $crate::secret::PimSecretError> {
                match *self {
                    $($(#[$variant_attr])* Self::$variant(ref source) => {
                        $crate::secret::PimSecret::get(source, io).await
                    })*
                }
            }

            fn forget(&self) {
                match *self {
                    $($(#[$variant_attr])* Self::$variant(ref source) => {
                        $crate::secret::PimSecret::<V>::forget(source)
                    })*
                }
            }
        }
    };
}

/// The failure of a secret source.
///
/// It never carries what a command printed on its standard output,
/// which may hold the secret.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PimSecretError {
    /// The command has no program.
    EmptyCommand,
    /// The command failed.
    Command {
        /// The program then its arguments.
        argv: Vec<String>,
        /// Its exit code, `None` when a signal ended it or it could not
        /// start.
        status: Option<i32>,
        /// What it wrote on its standard error, or why it could not
        /// start.
        stderr: String,
    },
}

impl fmt::Display for PimSecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCommand => f.write_str("Secret command is empty"),
            Self::Command { argv, stderr, .. } => {
                let program = argv.first().map(String::as_str).unwrap_or_default();

                match stderr.trim() {
                    "" => write!(f, "Secret command {program} failed"),
                    stderr => write!(f, "Secret command {program} failed: {stderr}"),
                }
            }
        }
    }
}

impl Error for PimSecretError {}

/// What [`pim_secret!`](crate::pim_secret) names, so that an application
/// needs no dependency of its own for it.
#[doc(hidden)]
pub mod __private {
    pub use io_free::io::Io;
    pub use secrecy::SecretString;
}
