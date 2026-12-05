//! # Mail
//!
//! The mail domain: its requests, the vocabulary a mail coroutine runs
//! over, and the coroutines carrying its rules.

pub mod add;
pub mod bound;
pub mod send;
pub mod submit;

use io_free::{vocab, vocab::Yields};

use crate::mail::{add::PimMailAdd, submit::PimMailSubmit};

vocab! {
    PimMail, PimMailYield, PimMailReply {
        Submit(PimMailSubmit),
        Add(PimMailAdd),
    }
}

/// What sending a message consumes: a submission, and an addition for
/// the copy a backend does not file itself.
pub trait PimMailSendIo: Yields<PimMailSubmit> + Yields<PimMailAdd> {}

impl<V: Yields<PimMailSubmit> + Yields<PimMailAdd>> PimMailSendIo for V {}
