//! # Errors
//!
//! What a backend answers when it does not serve a capability, refuses
//! a request or fails it.

use core::{error::Error, fmt};

use alloc::sync::Arc;

/// The error of a backend, shared so that an error stays cheap to clone.
pub type PimSource = Arc<dyn Error + Send + Sync>;

/// The failure of a capability asked of a backend.
///
/// A refusal or a failure carries the backend's own error as its source,
/// so that an application can tell its causes apart by downcasting.
#[derive(Clone, Debug)]
pub enum PimError {
    /// The backend does not serve the capability, and did nothing of
    /// what the request asked.
    Unsupported,
    /// The backend refused the request before acting on it.
    Refused(PimSource),
    /// The request failed, possibly after the backend acted on it.
    Failed(PimSource),
}

impl PimError {
    /// A refusal caused by `err`.
    pub fn refused(err: impl Error + Send + Sync + 'static) -> Self {
        Self::Refused(Arc::new(err))
    }

    /// A failure caused by `err`.
    pub fn failed(err: impl Error + Send + Sync + 'static) -> Self {
        Self::Failed(Arc::new(err))
    }

    /// The backend's own error, if any.
    pub fn backend(&self) -> Option<&(dyn Error + Send + Sync + 'static)> {
        match self {
            Self::Unsupported => None,
            Self::Refused(err) | Self::Failed(err) => Some(err.as_ref()),
        }
    }
}

impl fmt::Display for PimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("Backend does not serve this capability"),
            Self::Refused(_) => f.write_str("Backend refused the request"),
            Self::Failed(_) => f.write_str("Backend request failed"),
        }
    }
}

impl Error for PimError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unsupported => None,
            Self::Refused(err) | Self::Failed(err) => Some(err.as_ref()),
        }
    }
}
