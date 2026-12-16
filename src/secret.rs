//! # Secret
//!
//! A password or token as an application configures it, [`PimSecret`]:
//! held as is, or printed by a command the host runs once for every
//! backend of an account sharing its memo.

use alloc::{format, string::String, sync::Arc, vec::Vec};

use std::{collections::HashMap, sync::Mutex};

use io_free::{io::Io, vocab::Yields};
use io_process::{ProcessAsk, ProcessCommand, ProcessExec};
use secrecy::SecretString;

use crate::error::{PimError, PimErrorCode, Result};

/// A secret: held as is, or the first line a command prints, its value
/// kept in the memo the backends of an account share so that it runs
/// once.
pub enum PimSecret {
    /// The secret itself.
    Raw(SecretString),
    /// The command printing it.
    Command {
        /// The program then its arguments.
        argv: Vec<String>,
        /// The memo of the account.
        memo: Arc<PimSecretMemo>,
    },
}

impl PimSecret {
    /// The secret, a command's value taken from the memo, else run by the
    /// host and kept.
    pub async fn get<V: Yields<ProcessExec>>(&self, io: Io<V>) -> Result<SecretString> {
        let (argv, memo) = match self {
            Self::Raw(secret) => return Ok(secret.clone()),
            Self::Command { argv, memo } => (argv, memo),
        };

        if let Some(value) = memo.lock().unwrap().get(argv) {
            return Ok(value.clone());
        }

        let command = ProcessCommand {
            argv: argv.clone(),
            stdin: Vec::new(),
        };
        let output = io.exec(command).await;

        if output.status != Some(0) {
            let text = format!("command {argv:?} failed");
            return Err(PimError::new(PimErrorCode::Secret, text));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let value = SecretString::from(stdout.lines().next().unwrap_or_default());
        memo.lock().unwrap().insert(argv.clone(), value.clone());
        Ok(value)
    }

    /// Forgets the value of a command, once a server refused it.
    pub fn forget(&self) {
        if let Self::Command { argv, memo } = self {
            memo.lock().unwrap().remove(argv);
        }
    }
}

/// The values of the secret commands of an account, by argv.
pub type PimSecretMemo = Mutex<HashMap<Vec<String>, SecretString>>;
