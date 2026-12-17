//! # Mail
//!
//! The mail capabilities and what they exchange: [`mailbox`] lists,
//! creates, renames and deletes the mailboxes, [`envelope`] lists the
//! message summaries, [`search`] searches them, [`message`] reads and
//! submits a message, adds one to a mailbox, copies, moves and deletes
//! messages, [`flag`] writes the flags of messages, [`vacation`] reads and
//! changes the auto-reply. [`send`] submits a message through one backend
//! and adds its copy to another. [`flag`], [`header`] and [`part`] hold
//! the rules every binding reads a message by.

pub mod envelope;
pub mod flag;
pub mod header;
pub mod mailbox;
pub mod message;
pub mod part;
pub mod search;
pub mod send;
pub mod vacation;
