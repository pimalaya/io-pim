//! # Command secret
//!
//! A secret printed by a program, such as a password manager, read from
//! the first line of its standard output.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use io_free::{io::Io, vocab::Yields};
use io_process::{ProcessAsk, ProcessCommand, ProcessExec};
use log::debug;
use secrecy::SecretString;

use crate::secret::{PimSecret, PimSecretError};

/// A program printing a secret.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PimSecretCommand {
    /// The program then its arguments; a shell line is the shell then
    /// its flag and the line.
    pub argv: Vec<String>,
}

impl<V: Yields<ProcessExec>> PimSecret<V> for PimSecretCommand {
    /// Runs the program with nothing on its standard input, the host
    /// lending it the terminal when there is one, and reads the first
    /// line it prints, its line ending trimmed and any byte that is not
    /// UTF-8 replaced.
    async fn get(&self, io: Io<V>) -> Result<SecretString, PimSecretError> {
        if self.argv.is_empty() {
            return Err(PimSecretError::EmptyCommand);
        }

        debug!("run secret command");
        let command = ProcessCommand {
            argv: self.argv.clone(),
            stdin: Vec::new(),
        };
        let output = io.exec(command).await;

        if output.status != Some(0) {
            return Err(PimSecretError::Command {
                argv: self.argv.clone(),
                status: output.status,
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            });
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let line = stdout.lines().next().unwrap_or(stdout.as_ref());
        let secret = line.trim_matches(['\r', '\n']);

        Ok(SecretString::from(secret))
    }
}
