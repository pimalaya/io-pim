//! The backends as their crates would ship them behind a `pim` feature,
//! kept in tests so that no other crate changes.

pub mod fake;
pub mod sendmail;
pub mod smtp;

use std::{error::Error, fmt};

/// An error standing in for a backend's own, by its message.
#[derive(Debug)]
pub struct TestError(pub String);

impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for TestError {}
