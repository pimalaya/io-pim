//! # Client
//!
//! An io-free app and the backends it runs ([`PimClient`]): the unit an
//! application keeps per use in series (unified commands, raw protocol
//! commands), and lends per thread or task in parallel through a pool
//! (`PimPool`, behind the `std` feature).

use crate::backends::PimBackends;

/// An app, holding the host's state (streams, buffers), and the backends
/// whose sessions live in it; a session runs only over the state it was
/// opened on, which a host may lend to one app after another.
pub struct PimClient<R, B> {
    /// The app.
    pub app: R,
    /// The backends.
    pub backends: PimBackends<B>,
}

impl<R, B> PimClient<R, B> {
    /// A client of `app` running `backends`.
    pub fn new(app: R, backends: PimBackends<B>) -> Self {
        Self { app, backends }
    }
}
