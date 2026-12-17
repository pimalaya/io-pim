//! # Secret
//!
//! The password or token of an account as a binding asks it of the host,
//! named by a [`PimSecretKey`]: [`PimSecretGet`] when a session opens,
//! [`PimSecretForget`] once a server refused it. How the host obtains a
//! secret and whether it keeps it are its own; both requests go to
//! [`PimSecretSlot`], served by the one module [`PimSecretVocab`] names.

use io_free::{
    slot::Route,
    vocab,
    vocab::{Request, Yields},
};
use secrecy::SecretString;

use crate::error::Result;

/// The key of a secret, opaque to the library: the host assigns one to
/// each secret of an account when it builds the binding configurations.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PimSecretKey(pub u32);

/// The slot of the secret requests: the host's secrets.
pub enum PimSecretSlot {}

/// The value of a secret, asked when a session opens. The host fails a
/// resolution with [`PimErrorCode::Secret`](crate::error::PimErrorCode).
pub enum PimSecretGet {}

impl Request for PimSecretGet {
    type Params = PimSecretKey;
    type Output<'a> = Result<SecretString>;
}

/// The request goes to [`PimSecretSlot`].
impl Route for PimSecretGet {
    type Slot = PimSecretSlot;
}

/// Tells the host a server refused a secret, so that it does not hand
/// the same value again.
pub enum PimSecretForget {}

impl Request for PimSecretForget {
    type Params = PimSecretKey;
    type Output<'a> = ();
}

/// The request goes to [`PimSecretSlot`].
impl Route for PimSecretForget {
    type Slot = PimSecretSlot;
}

/// Every secret request: what a host holding the secrets of an account
/// answers.
pub trait PimSecretIo: Yields<PimSecretGet> + Yields<PimSecretForget> {}

impl<V> PimSecretIo for V where V: Yields<PimSecretGet> + Yields<PimSecretForget> {}

vocab! {
    PimSecretVocab, PimSecretYield, PimSecretOutput {
        Get(PimSecretGet),
        Forget(PimSecretForget),
    }
}
