//! # Send
//!
//! A message sent through one backend and its copy added to another, the
//! composition an account sending and storing apart runs over
//! [`PimSubmit`] and [`PimMessageAdd`]: [`pim_message_send`]. Whether a
//! copy is asked, and where, is the application's.

use alloc::string::String;

use io_free::io::Io;

use crate::{
    error::{PimError, PimErrorCode, Result},
    mail::{
        flag::PimFlag,
        message::{PimMessageAdd, PimSubmit},
    },
};

/// What became of the copy of a message sent.
#[derive(Debug)]
pub enum PimMessageSendOutput {
    /// No copy was asked, or no storage keeps one.
    Sent,
    /// The copy was added, under its id when the backend names it.
    Filed(Option<String>),
    /// The copy failed, the message sent all the same.
    Unfiled(PimError),
}

/// Submits `message` through `sender`, else through `storage` submitting
/// itself, then adds its copy to `storage` in the mailbox `copy` names
/// with its flags ([`PimMessageAdd::message_file`]).
///
/// Only the submission fails the send; without a sender nor a storage it
/// is unsupported.
pub async fn pim_message_send<V, S, T>(
    io: Io<V>,
    sender: Option<&mut S>,
    mut storage: Option<&mut T>,
    message: &[u8],
    copy: Option<(&str, &[PimFlag])>,
) -> Result<PimMessageSendOutput>
where
    S: PimSubmit<V>,
    T: PimSubmit<V> + PimMessageAdd<V>,
{
    match (sender, &mut storage) {
        (Some(sender), _) => sender.submit(io, message).await?,
        (None, Some(storage)) => storage.submit(io, message).await?,
        (None, None) => return Err(PimError::new(PimErrorCode::Unsupported, "submit")),
    }

    let Some((storage, (mailbox, flags))) = storage.zip(copy) else {
        return Ok(PimMessageSendOutput::Sent);
    };

    match storage.message_file(io, mailbox, message, flags).await {
        Ok(id) => Ok(PimMessageSendOutput::Filed(id)),
        Err(err) => Ok(PimMessageSendOutput::Unfiled(err)),
    }
}

#[cfg(test)]
mod tests {
    use core::{
        future::Future,
        pin::pin,
        task::{Context, Poll, Waker},
    };

    use alloc::{format, string::String, vec, vec::Vec};

    use io_free::{io::Io, vocab};

    use crate::{
        error::{PimError, PimErrorCode, Result},
        mail::{
            flag::{PimFlag, PimFlagIana},
            message::{PimMessageAdd, PimSubmit},
            search::PimSearchMatch,
            send::*,
        },
    };

    vocab! {
        Hand, HandYield, HandOutput {
            Match(PimSearchMatch),
        }
    }

    const IO: Io<Hand> = Io::new();

    /// A backend telling what it was asked, its submission or its
    /// addition failing when told so.
    #[derive(Default)]
    struct Told {
        asked: Vec<String>,
        submits: bool,
        fails: bool,
    }

    impl PimSubmit<Hand> for Told {
        async fn submit(&mut self, _io: Io<Hand>, message: &[u8]) -> Result<()> {
            if !self.submits {
                return Err(PimError::new(PimErrorCode::Unsupported, "submit"));
            }
            self.asked.push(format!("submit {}", message.len()));
            Ok(())
        }
    }

    impl PimMessageAdd<Hand> for Told {
        async fn message_add(
            &mut self,
            _io: Io<Hand>,
            mailbox: &str,
            _message: &[u8],
            flags: &[PimFlag],
        ) -> Result<Option<String>> {
            self.asked.push(format!("add {mailbox} {}", flags.len()));
            match self.fails {
                true => Err(PimError::new(PimErrorCode::QuotaExceeded, "full")),
                false => Ok(Some(String::from("7"))),
            }
        }
    }

    fn run<F: Future>(future: F) -> F::Output {
        let mut cx = Context::from_waker(Waker::noop());
        match pin!(future).poll(&mut cx) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the backend asked the host"),
        }
    }

    fn told(submits: bool, fails: bool) -> Told {
        Told {
            submits,
            fails,
            ..Default::default()
        }
    }

    const SEEN: [PimFlag; 0] = [];

    #[test]
    fn a_sender_submits_then_the_storage_files_the_copy() {
        let (mut sender, mut storage) = (told(true, false), told(false, false));
        let flags = [PimFlag::from_iana(PimFlagIana::Seen)];
        let copy = Some(("Sent", flags.as_slice()));
        let sent = run(pim_message_send(
            IO,
            Some(&mut sender),
            Some(&mut storage),
            b"hi",
            copy,
        ));

        assert!(matches!(sent, Ok(PimMessageSendOutput::Filed(Some(id))) if id == "7"));
        assert_eq!(vec![String::from("submit 2")], sender.asked);
        assert_eq!(vec![String::from("add Sent 1")], storage.asked);
    }

    #[test]
    fn a_storage_submitting_itself_sends_without_a_sender() {
        let mut storage = told(true, false);
        let sent = run(pim_message_send::<Hand, Told, Told>(
            IO,
            None,
            Some(&mut storage),
            b"hi",
            None,
        ));

        assert!(matches!(sent, Ok(PimMessageSendOutput::Sent)));
        assert_eq!(vec![String::from("submit 2")], storage.asked);
    }

    #[test]
    fn a_failed_copy_never_fails_the_send() {
        let mut storage = told(true, true);
        let copy = Some(("Sent", SEEN.as_slice()));
        let sent = run(pim_message_send::<Hand, Told, Told>(
            IO,
            None,
            Some(&mut storage),
            b"hi",
            copy,
        ));

        let Ok(PimMessageSendOutput::Unfiled(err)) = sent else {
            panic!("the copy did not fail");
        };
        assert_eq!("quota-exceeded", err.code.name());
        assert_eq!(2, storage.asked.len());
    }

    #[test]
    fn a_failed_submission_files_nothing() {
        let (mut sender, mut storage) = (told(false, false), told(false, false));
        let copy = Some(("Sent", SEEN.as_slice()));
        let sent = run(pim_message_send(
            IO,
            Some(&mut sender),
            Some(&mut storage),
            b"hi",
            copy,
        ));

        assert_eq!("unsupported", sent.unwrap_err().code.name());
        assert!(storage.asked.is_empty());

        let alone = run(pim_message_send::<Hand, Told, Told>(
            IO, None, None, b"hi", None,
        ));
        assert_eq!("unsupported", alone.unwrap_err().code.name());
    }
}
