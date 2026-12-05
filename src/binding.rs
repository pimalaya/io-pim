//! # Bindings
//!
//! What ties a domain request to the backends of an account: backends in
//! the application's order of preference, each resolved by its kind to
//! the layer serving the request.
//!
//! A layer gets the id of its backend, never its configuration: it asks
//! the application for it, and for its sessions, through requests of its
//! protocol crate. Only the backend serving the request is asked, and
//! only when its layer runs.

use core::{error::Error, fmt, future::Future, pin::Pin};

use alloc::{boxed::Box, string::String, vec::Vec};

use io_free::io::Io;

use crate::error::PimError;

/// The future a layer returns, boxed so that a function pointer can name
/// it, and `Send` so that a multi-threaded host can move it.
pub type PimFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A layer serving a domain request with params `P` over the transport
/// vocabulary `V`, given the id of the backend it is bound to.
pub type PimLayer<V, P, T> =
    for<'a> fn(Io<V>, &'a str, &'a P) -> PimFuture<'a, Result<T, PimError>>;

/// A backend of an account, as the application names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PimBackend<'a> {
    /// What the layer asks the application about, such as `smtp` or
    /// `work/smtp`.
    pub id: &'a str,
    /// What picks the layer, such as `smtp` or `sendmail`.
    pub kind: &'a str,
}

/// One backend bound to a domain request, with the layer its kind
/// resolved to.
pub struct PimBound<V, P: 'static, T: 'static> {
    /// The id of the backend.
    pub backend: String,
    /// The layer serving the request on it.
    pub layer: PimLayer<V, P, T>,
}

impl<V, P, T> PimBound<V, P, T> {
    /// Resolves each backend, in order, by its kind, through `serves`,
    /// which names the layer serving the request for a kind, if any.
    ///
    /// Fails on the first backend whose kind no layer serves, before any
    /// I/O.
    pub fn resolve(
        backends: &[PimBackend<'_>],
        capability: &'static str,
        serves: impl Fn(&str) -> Option<PimLayer<V, P, T>>,
    ) -> Result<Vec<Self>, PimBindError> {
        let mut bound = Vec::with_capacity(backends.len());

        for backend in backends {
            let Some(layer) = serves(backend.kind) else {
                return Err(PimBindError::Unserved {
                    backend: String::from(backend.id),
                    kind: String::from(backend.kind),
                    capability,
                });
            };

            bound.push(Self {
                backend: String::from(backend.id),
                layer,
            });
        }

        Ok(bound)
    }
}

/// Asks `params` of each bound backend in order, passing to the next one
/// only when a layer answers [`PimError::Unsupported`].
///
/// Any other answer ends the request: a request retried elsewhere after
/// a failure may be a request done twice.
pub async fn pim_bound_ask<V, P, T>(
    io: Io<V>,
    bound: &[PimBound<V, P, T>],
    params: &P,
) -> Result<T, PimError> {
    for bound in bound {
        match (bound.layer)(io, &bound.backend, params).await {
            Err(PimError::Unsupported) => continue,
            answer => return answer,
        }
    }

    Err(PimError::Unsupported)
}

/// Errors raised while binding backends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PimBindError {
    /// No layer compiled in serves the capability for this backend's
    /// kind.
    Unserved {
        /// The id of the backend.
        backend: String,
        /// Its kind.
        kind: String,
        /// The pimdir capability asked of it.
        capability: &'static str,
    },
}

impl fmt::Display for PimBindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unserved {
                backend,
                kind,
                capability,
            } => write!(f, "No {kind} layer serves {capability} for {backend}"),
        }
    }
}

impl Error for PimBindError {}
