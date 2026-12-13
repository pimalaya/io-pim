//! # Secret memo
//!
//! The values of secret commands, kept so that a command several
//! backends of an account name runs once when their resolutions follow
//! each other. Two resolutions running at once, as instances on
//! threads, may both run it: the memo is locked around its reads and
//! writes only, not across the command.

use std::sync::{Mutex, PoisonError};

use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

use io_free::{io::Io, vocab::Yields};
use io_process::ProcessExec;
use secrecy::SecretString;

use crate::secret::{PimSecret, PimSecretError, command::PimSecretCommand};

/// The values of the secret commands already run, by their argv.
///
/// It holds secrets in memory for as long as it lives: an application
/// keeps one per account and per run.
#[derive(Debug, Default)]
pub struct PimSecretMemo {
    values: Mutex<BTreeMap<Vec<String>, SecretString>>,
}

impl PimSecretMemo {
    /// The value of the command `argv`, if it ran.
    pub fn get(&self, argv: &[String]) -> Option<SecretString> {
        let values = self.values.lock().unwrap_or_else(PoisonError::into_inner);
        values.get(argv).cloned()
    }

    /// Keeps the value of the command `argv`.
    pub fn insert(&self, argv: Vec<String>, value: SecretString) {
        let mut values = self.values.lock().unwrap_or_else(PoisonError::into_inner);
        values.insert(argv, value);
    }

    /// Forgets the value of the command `argv`.
    pub fn forget(&self, argv: &[String]) {
        let mut values = self.values.lock().unwrap_or_else(PoisonError::into_inner);
        values.remove(argv);
    }
}

/// A secret command whose value is kept in a memo shared by an account.
#[derive(Clone, Debug)]
pub struct PimSecretMemoCommand {
    /// The memo of the account.
    pub memo: Arc<PimSecretMemo>,
    /// The command printing the secret.
    pub command: PimSecretCommand,
}

impl<V: Yields<ProcessExec>> PimSecret<V> for PimSecretMemoCommand {
    /// Takes the value from the memo, else runs the command and keeps its
    /// value; a resolution of the same command running at once runs it
    /// too.
    async fn get(&self, io: Io<V>) -> Result<SecretString, PimSecretError> {
        if let Some(value) = self.memo.get(&self.command.argv) {
            return Ok(value);
        }

        let value = self.command.get(io).await?;
        self.memo.insert(self.command.argv.clone(), value.clone());

        Ok(value)
    }

    fn forget(&self) {
        self.memo.forget(&self.command.argv);
    }
}
