//! # Bindings
//!
//! What ties a domain request to the backends of an account: endpoints
//! in the application's order of preference, each resolved by its scheme
//! to the layer serving the request.

use core::{error::Error, fmt, future::Future, pin::Pin};

use alloc::{boxed::Box, string::String, vec::Vec};

use io_free::io::Io;

use crate::error::PimError;

/// The future a layer returns, boxed so that a function pointer can name
/// it.
pub type PimFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// A layer serving a domain request with params `P` over the transport
/// vocabulary `V`, the endpoint it is bound to in hand.
pub type PimLayer<V, P, T> =
    for<'a> fn(Io<V>, &'a str, &'a P) -> PimFuture<'a, Result<T, PimError>>;

/// One endpoint bound to a domain request, with the layer its scheme
/// resolved to.
pub struct PimBound<V, P: 'static, T: 'static> {
    /// The endpoint as configured, such as `smtps://smtp.example.org`.
    pub endpoint: String,
    /// The layer serving the request on it.
    pub layer: PimLayer<V, P, T>,
}

impl<V, P, T> PimBound<V, P, T> {
    /// Resolves each endpoint, in order, by its scheme, through `serves`,
    /// which names the layer serving the request for a scheme, if any.
    ///
    /// Fails on the first endpoint whose scheme no layer serves, before
    /// any I/O.
    pub fn resolve(
        endpoints: &[&str],
        capability: &'static str,
        serves: impl Fn(&str) -> Option<PimLayer<V, P, T>>,
    ) -> Result<Vec<Self>, PimBindError> {
        let mut bound = Vec::with_capacity(endpoints.len());

        for endpoint in endpoints {
            let scheme = pim_scheme(endpoint);
            let Some(layer) = serves(scheme) else {
                return Err(PimBindError::Unserved {
                    endpoint: String::from(*endpoint),
                    capability,
                });
            };

            bound.push(Self {
                endpoint: String::from(*endpoint),
                layer,
            });
        }

        Ok(bound)
    }
}

/// Asks `params` of each bound endpoint in order, passing to the next
/// one only when a layer answers [`PimError::Unsupported`].
///
/// Any other answer ends the request: a request retried elsewhere after
/// a failure may be a request done twice.
pub async fn pim_bound_ask<V, P, T>(
    io: Io<V>,
    bound: &[PimBound<V, P, T>],
    params: &P,
) -> Result<T, PimError> {
    for bound in bound {
        match (bound.layer)(io, &bound.endpoint, params).await {
            Err(PimError::Unsupported) => continue,
            answer => return answer,
        }
    }

    Err(PimError::Unsupported)
}

/// The scheme of an endpoint: what comes before its first colon, the
/// whole endpoint when it has none.
pub fn pim_scheme(endpoint: &str) -> &str {
    match endpoint.split_once(':') {
        Some((scheme, _)) => scheme,
        None => endpoint,
    }
}

/// Errors raised while binding endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PimBindError {
    /// No layer compiled in serves the capability on this endpoint's
    /// scheme.
    Unserved {
        /// The endpoint as configured.
        endpoint: String,
        /// The pimdir capability asked of it.
        capability: &'static str,
    },
}

impl fmt::Display for PimBindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unserved {
                endpoint,
                capability,
            } => write!(f, "No backend serves {capability} on {endpoint}"),
        }
    }
}

impl Error for PimBindError {}
