//! # Secrets
//!
//! A credential as an application's configuration writes it, resolved
//! by the layer using it, so that a secret is read only by the backend
//! the binding retained, and only when it runs.

use core::{error::Error, fmt};

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use io_free::{
    io::Io,
    process::{ProcessCommand, ProcessExec},
    vocab::{Vocab, Yields},
};

/// A secret, written as is or as a command printing it.
#[derive(Clone, PartialEq, Eq)]
pub enum PimSecret {
    /// The secret itself.
    Raw(String),
    /// A program and its arguments, printing the secret on the first
    /// line of its standard output.
    Command(Vec<String>),
}

impl fmt::Debug for PimSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Raw(_) => f.write_str("Raw(..)"),
            Self::Command(argv) => f.debug_tuple("Command").field(argv).finish(),
        }
    }
}

/// Resolves `secret`, running its command through [`ProcessExec`]: the
/// first line of what it prints.
pub async fn pim_secret_resolve<V: Vocab + Yields<ProcessExec>>(
    io: Io<V>,
    secret: &PimSecret,
) -> Result<String, PimSecretError> {
    let argv = match secret {
        PimSecret::Raw(secret) => return Ok(secret.clone()),
        PimSecret::Command(argv) if argv.is_empty() => {
            return Err(PimSecretError::EmptyCommand);
        }
        PimSecret::Command(argv) => argv.clone(),
    };

    let program = argv[0].clone();
    let command = ProcessCommand {
        argv,
        stdin: Vec::new(),
    };
    let output = io.exec(command).await;

    if output.status != Some(0) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = match (stderr.trim(), output.status) {
            ("", Some(status)) => format!("exit status {status}"),
            ("", None) => String::from("no exit status"),
            (stderr, _) => String::from(stderr),
        };
        return Err(PimSecretError::Command { program, reason });
    }

    let Ok(stdout) = core::str::from_utf8(&output.stdout) else {
        return Err(PimSecretError::NotUtf8 { program });
    };

    Ok(stdout.lines().next().unwrap_or_default().to_string())
}

/// Errors raised while resolving a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PimSecretError {
    /// The command has no program.
    EmptyCommand,
    /// The command failed; its standard output, which may hold the
    /// secret, is never reported.
    Command {
        /// The program run.
        program: String,
        /// Its trimmed standard error, or its exit status when it wrote
        /// none.
        reason: String,
    },
    /// The command printed something that is not UTF-8.
    NotUtf8 {
        /// The program run.
        program: String,
    },
}

impl fmt::Display for PimSecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCommand => f.write_str("Empty secret command"),
            Self::Command { program, reason } => {
                write!(f, "Secret command {program} failed: {reason}")
            }
            Self::NotUtf8 { program } => write!(f, "Secret command {program} printed no UTF-8"),
        }
    }
}

impl Error for PimSecretError {}
