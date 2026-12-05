//! # Raw secret
//!
//! A secret written as is in the application's configuration.

use io_free::{io::Io, vocab::Vocab};
use secrecy::SecretString;

use crate::secret::{PimSecret, PimSecretError};

/// A secret held as is.
#[derive(Clone, Debug)]
pub struct PimSecretRaw(pub SecretString);

impl<V: Vocab> PimSecret<V> for PimSecretRaw {
    async fn get(&self, _io: Io<V>) -> Result<SecretString, PimSecretError> {
        Ok(self.0.clone())
    }
}
