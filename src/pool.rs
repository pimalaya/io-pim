//! # Pool
//!
//! Interchangeable clients lent to threads or tasks running in parallel
//! ([`PimPool`]); in series one client per use is enough.

use std::{
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
    vec::Vec,
};

/// Idle clients, a new one opened when none is idle.
pub struct PimPool<T, F> {
    idle: Mutex<Vec<T>>,
    open: F,
    opened: AtomicUsize,
}

impl<T, F: Fn() -> T> PimPool<T, F> {
    /// An empty pool opening its clients with `open`.
    pub fn new(open: F) -> Self {
        Self {
            idle: Mutex::new(Vec::new()),
            open,
            opened: AtomicUsize::new(0),
        }
    }

    /// An idle client, else a new one.
    pub fn take(&self) -> T {
        let idle = self.idle.lock();
        let idle = idle.unwrap_or_else(PoisonError::into_inner).pop();

        idle.unwrap_or_else(|| {
            self.opened.fetch_add(1, Ordering::Relaxed);
            (self.open)()
        })
    }

    /// Gives `client` back, idle.
    pub fn put(&self, client: T) {
        let mut idle = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        idle.push(client);
    }

    /// How many clients the pool opened.
    pub fn opened(&self) -> usize {
        self.opened.load(Ordering::Relaxed)
    }
}
