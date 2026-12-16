//! # Mail
//!
//! The mail capabilities and what they exchange: [`mailbox`] lists the
//! mailboxes, [`envelope`] the message summaries, [`message`] submits a
//! message and adds one to a mailbox. [`flag`], [`header`] and [`part`]
//! hold the rules every binding reads a message by.

pub mod envelope;
pub mod flag;
pub mod header;
pub mod mailbox;
pub mod message;
pub mod part;
