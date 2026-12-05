//! Secrets resolved over the vocabulary of their backend: as is, from a
//! command, once per memo, and through an application's enum.

mod common;

use std::sync::Arc;

use io_free::io::Io;
use io_pim::{
    pim_secret,
    secret::{
        PimSecret, PimSecretError, command::PimSecretCommand, memo::PimSecretMemo,
        memo::PimSecretMemoCommand, raw::PimSecretRaw,
    },
};
use secrecy::{ExposeSecret, SecretString};

use crate::common::{Test, output, run};

pim_secret! {
    /// The secret sources of a test application.
    enum Secret {
        Raw(PimSecretRaw),
        Command(PimSecretMemoCommand),
    }
}

fn argv(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| String::from(*arg)).collect()
}

fn get<S: PimSecret<Test>>(secret: &S, stdout: &[u8]) -> (Result<String, PimSecretError>, usize) {
    let (value, runs) = run(secret.get(Io::<Test>::new()), |_| output(0, stdout, b""));
    let value = value.map(|value| String::from(value.expose_secret()));
    (value, runs.len())
}

#[test]
fn a_command_gives_the_first_line_it_prints() {
    let command = PimSecretCommand {
        argv: argv(&["pass", "show", "smtp"]),
    };

    assert_eq!(
        get(&command, b"s3cret\r\nlogin: alice\n"),
        (Ok("s3cret".into()), 1)
    );
    assert_eq!(get(&command, b"s3cret"), (Ok("s3cret".into()), 1));
    assert_eq!(
        get(&command, b"s\xffcret\n"),
        (Ok("s\u{fffd}cret".into()), 1)
    );
}

#[test]
fn a_failing_command_reports_its_error_never_its_output() {
    let command = PimSecretCommand {
        argv: argv(&["pass", "show", "missing"]),
    };

    let (value, runs) = run(command.get(Io::<Test>::new()), |_| {
        output(1, b"half a secret", b"Error: missing is not in the store\n")
    });

    let expected = PimSecretError::Command {
        argv: argv(&["pass", "show", "missing"]),
        status: Some(1),
        stderr: String::from("Error: missing is not in the store\n"),
    };
    assert_eq!(value.unwrap_err(), expected);
    assert!(!format!("{expected} {expected:?}").contains("half a secret"));
    assert_eq!(runs[0].stdin, b"");
}

#[test]
fn an_empty_command_runs_nothing() {
    let command = PimSecretCommand::default();
    assert_eq!(get(&command, b""), (Err(PimSecretError::EmptyCommand), 0));
}

#[test]
fn a_memo_runs_a_command_once_for_every_backend_naming_it() {
    let memo = Arc::new(PimSecretMemo::default());
    let command = PimSecretCommand {
        argv: argv(&["pass", "show", "work"]),
    };
    let imap = PimSecretMemoCommand {
        memo: memo.clone(),
        command: command.clone(),
    };
    let smtp = PimSecretMemoCommand {
        memo: memo.clone(),
        command,
    };

    assert_eq!(get(&imap, b"s3cret\n"), (Ok("s3cret".into()), 1));
    assert_eq!(get(&smtp, b"other\n"), (Ok("s3cret".into()), 0));

    PimSecret::<Test>::forget(&smtp);
    assert_eq!(get(&imap, b"changed\n"), (Ok("changed".into()), 1));
}

#[test]
fn an_enum_of_sources_goes_to_the_variant() {
    let raw = Secret::Raw(PimSecretRaw(SecretString::from("raw")));
    assert_eq!(get(&raw, b""), (Ok("raw".into()), 0));

    let memo = Arc::new(PimSecretMemo::default());
    let command = Secret::Command(PimSecretMemoCommand {
        memo: memo.clone(),
        command: PimSecretCommand {
            argv: argv(&["pass", "show", "work"]),
        },
    });
    assert_eq!(get(&command, b"s3cret\n"), (Ok("s3cret".into()), 1));

    PimSecret::<Test>::forget(&command);
    assert!(memo.get(&argv(&["pass", "show", "work"])).is_none());
}
