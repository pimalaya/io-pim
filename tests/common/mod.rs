//! A host answering the program runs of the tests' coroutines, recording
//! each.

#![allow(dead_code)]

use std::{future::Future, pin::pin};

use io_free::{
    buffer::ReadBuffer,
    pump::{Pump, PumpState},
    vocab,
};
use io_process::{ProcessCommand, ProcessExec, ProcessOutput};

vocab! {
    Test, TestYield, TestOutput {
        Exec(ProcessExec),
    }
}

/// Runs `coroutine`, answering each program run with `exec`, and
/// returns its output with the commands it ran.
pub fn run<F: Future>(
    coroutine: F,
    mut exec: impl FnMut(&ProcessCommand) -> ProcessOutput,
) -> (F::Output, Vec<ProcessCommand>) {
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Test, _, _>::new(coroutine, ReadBuffer::new(1, 1));
    let mut runs = Vec::new();

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                TestYield::Exec(command) => {
                    answer.reply(TestOutput::Exec(exec(&command)));
                    runs.push(command);
                }
            },
            PumpState::Complete(output) => break output,
        }
    };

    (output, runs)
}

/// Runs `coroutine`, which runs no program.
pub fn run_pure<F: Future>(coroutine: F) -> F::Output {
    let (output, runs) = run(coroutine, |_| unreachable!("no program to run"));
    assert!(runs.is_empty());
    output
}

/// A program printing `stdout` and exiting with `status`.
pub fn output(status: i32, stdout: &[u8], stderr: &[u8]) -> ProcessOutput {
    ProcessOutput {
        status: Some(status),
        stdout: stdout.to_vec(),
        stderr: stderr.to_vec(),
    }
}

/// Asserts that `value` is `Send`.
pub fn assert_send<T: Send>(value: T) -> T {
    value
}
