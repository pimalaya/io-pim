//! # Process
//!
//! Secret commands run by io-process-std on real programs of the system:
//! the line they print, their failures, and a memo running one once.

#![cfg(unix)]

#[cfg(feature = "std")]
use std::{env, fs, process, sync::Arc};

use io_free::{app, run::Run};
#[cfg(feature = "std")]
use io_pim::secret::memo::{PimSecretMemo, PimSecretMemoCommand};
use io_pim::secret::{PimSecret, PimSecretError, command::PimSecretCommand};
use secrecy::ExposeSecret;

app! {
    process: io_process_std;
}

fn argv(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| String::from(*arg)).collect()
}

fn shell(line: &str) -> PimSecretCommand {
    PimSecretCommand {
        argv: argv(&["/bin/sh", "-c", line]),
    }
}

fn get<S: PimSecret<AppVocab>>(secret: &S) -> Result<String, PimSecretError> {
    let mut app = App::new(&());
    let value = app.run(|io| secret.get(io))?;
    Ok(String::from(value.expose_secret()))
}

#[test]
fn a_program_printing_lines_gives_the_first() {
    let command = shell(r"printf 's3cret\r\nlogin: alice\n'");
    assert_eq!(get(&command), Ok(String::from("s3cret")));
}

#[test]
fn a_program_reads_no_input() {
    let command = shell("cat; echo s3cret");
    assert_eq!(get(&command), Ok(String::from("s3cret")));
}

#[test]
fn a_failing_program_reports_its_status_and_error_never_its_output() {
    let command = shell("printf 'half a %s' secret; echo missing >&2; exit 3");

    let err = get(&command).unwrap_err();

    let expected = PimSecretError::Command {
        argv: command.argv.clone(),
        status: Some(3),
        stderr: String::from("missing\n"),
    };
    assert_eq!(err, expected);
    assert!(!format!("{err} {err:?}").contains("half a secret"));
}

#[test]
fn a_program_killed_by_a_signal_has_no_status() {
    let command = shell("kill -9 $$");

    let Err(PimSecretError::Command { status, .. }) = get(&command) else {
        panic!("a killed program is a failure");
    };
    assert_eq!(status, None);
}

#[test]
fn a_program_that_cannot_start_says_why() {
    let command = PimSecretCommand {
        argv: argv(&["/nonexistent/secret-helper"]),
    };

    let Err(PimSecretError::Command { status, stderr, .. }) = get(&command) else {
        panic!("a program that cannot start is a failure");
    };
    assert_eq!(status, None);
    assert!(!stderr.is_empty());
}

#[cfg(feature = "std")]
#[test]
fn a_memo_runs_a_program_once_for_every_backend_naming_it() {
    let runs = env::temp_dir().join(format!("io-pim-memo-{}", process::id()));
    let memo = Arc::new(PimSecretMemo::default());
    let command = PimSecretCommand {
        argv: argv(&[
            "/bin/sh",
            "-c",
            r#"printf run >> "$0"; cat "$0""#,
            &runs.display().to_string(),
        ]),
    };
    let imap = PimSecretMemoCommand {
        memo: memo.clone(),
        command: command.clone(),
    };
    let smtp = PimSecretMemoCommand { memo, command };

    let first = get(&imap);
    let second = get(&smtp);
    PimSecret::<AppVocab>::forget(&smtp);
    let third = get(&imap);
    fs::remove_file(&runs).unwrap();

    assert_eq!(first, Ok(String::from("run")));
    assert_eq!(second, Ok(String::from("run")));
    assert_eq!(third, Ok(String::from("runrun")));
}
