//! # Capabilities
//!
//! The names of the capabilities a backend states, as pimdir STORAGE.md
//! Annex B defines them. A name never takes another meaning; one Annex B
//! does not define is added there first.

/// The name of a capability.
pub type PimCapability = &'static str;

/// Submits a message for delivery.
pub const MAIL_SUBMIT: PimCapability = "mail.submit";

/// Files the copy of a submitted message in the collection the
/// submission names, beside [`MAIL_SUBMIT`].
pub const MAIL_SUBMIT_COPY: PimCapability = "mail.submit.copy";

/// Adds a message to a collection.
pub const MAIL_MESSAGE_ADD: PimCapability = "mail.message.add";
