//! # Errors
//!
//! What a layer answers when it does not serve a domain request.

use core::{error::Error, fmt};

use alloc::string::String;

/// The failure of a domain request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PimError {
    /// The layer does not serve the request and did no I/O: the next
    /// bound endpoint may serve it.
    Unsupported,
    /// The backend refused the request, saying why.
    Refused(String),
    /// The request failed, possibly after the backend acted on it.
    Failed(String),
}

impl fmt::Display for PimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => write!(f, "No bound backend serves this request"),
            Self::Refused(reason) => write!(f, "Backend refused the request: {reason}"),
            Self::Failed(reason) => write!(f, "Backend request failed: {reason}"),
        }
    }
}

impl Error for PimError {}
