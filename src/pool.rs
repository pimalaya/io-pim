//! # Pools
//!
//! Instances of a backend handed out to the jobs of an application, one
//! while none authenticated, then as many as the pool's maximum.
//!
//! An instance is what one job runs on: a backend with its own session,
//! and in a host owning several, the host answering its requests, since
//! a session's stream is the host's. A job takes an instance, runs, and
//! puts it back, saying whether it authenticated. Running several jobs
//! at once is the host's business: one after another, on threads, or as
//! tasks.

use core::mem;

use alloc::vec::Vec;

/// Instances of a backend, kept between jobs.
#[derive(Debug)]
pub struct PimPool<T> {
    max: usize,
    idle: Vec<T>,
    warm: bool,
}

impl<T> PimPool<T> {
    /// A pool handing out at most `max` instances per [`Self::take`], one
    /// at least, and keeping at most `max` idle.
    ///
    /// It does not count the instances taken and not yet put back: two
    /// takes before a put may hand out more than `max` together.
    pub fn new(max: usize) -> Self {
        Self {
            max: max.max(1),
            idle: Vec::new(),
            warm: false,
        }
    }

    /// Takes instances for `jobs` jobs: idle ones first, the rest made by
    /// `make`, one only until an instance was put back warm, else at most
    /// the maximum.
    ///
    /// Taking one first means a wrong credential fails one
    /// authentication, not as many as the pool holds.
    pub fn take<E>(
        &mut self,
        jobs: usize,
        mut make: impl FnMut() -> Result<T, E>,
    ) -> Result<Vec<T>, E> {
        let limit = match self.warm {
            true => self.max,
            false => 1,
        };
        let count = jobs.min(limit);
        let mut instances = Vec::with_capacity(count);

        while instances.len() < count {
            match self.idle.pop() {
                Some(instance) => instances.push(instance),
                None => instances.push(make()?),
            }
        }

        Ok(instances)
    }

    /// Puts back an instance, `warm` once its job authenticated.
    ///
    /// Gives it back when the pool already keeps its maximum, for the
    /// host to close.
    pub fn put(&mut self, instance: T, warm: bool) -> Option<T> {
        self.warm |= warm;

        if self.idle.len() >= self.max {
            return Some(instance);
        }

        self.idle.push(instance);
        None
    }

    /// Gives back every idle instance, for the host to close.
    pub fn drain(&mut self) -> Vec<T> {
        mem::take(&mut self.idle)
    }
}
