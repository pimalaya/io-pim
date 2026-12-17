//! # Run
//!
//! The capabilities run blocking on an application's catalogue,
//! [`PimRun`]: each method runs one capability of the backend it is
//! given, as a protocol library's own extension trait runs its commands.

use alloc::string::String;

use io_free::run::Run;

use crate::{
    error::Result,
    mail::{
        envelope::{PimEnvelopeList, PimEnvelopes},
        flag::{PimFlag, PimFlagAdd, PimFlagRemove, PimFlagSet, PimFlagged},
        mailbox::{
            PimMailboxCreate, PimMailboxDelete, PimMailboxList, PimMailboxRename, PimMailboxes,
        },
        message::{
            PimMessage, PimMessageAdd, PimMessageCopy, PimMessageDelete, PimMessageGet,
            PimMessageMove, PimMessagesDeleted, PimMessagesDone, PimSubmit,
        },
        search::{PimEnvelopeSearch, PimSearch},
        send::{PimMessageSendOutput, pim_message_send},
        vacation::{PimVacation, PimVacationGet, PimVacationPatch, PimVacationSet},
    },
    session::PimSession,
};

/// The capabilities of a backend, run blocking on a catalogue holding
/// what the backend asks.
pub trait PimRun: Run {
    /// Opens the session of `backend` ([`PimSession::session_open`]).
    fn pim_session_open<B>(&mut self, backend: &mut B) -> Result<()>
    where
        B: PimSession<Self::Vocab>,
    {
        self.run(|io| backend.session_open(io))
    }

    /// Keeps the session of `backend` alive ([`PimSession::session_keep`]).
    fn pim_session_keep<B>(&mut self, backend: &mut B) -> Result<()>
    where
        B: PimSession<Self::Vocab>,
    {
        self.run(|io| backend.session_keep(io))
    }

    /// Lists the mailboxes ([`PimMailboxList`]).
    fn pim_mailbox_list<B>(&mut self, backend: &mut B, counts: bool) -> Result<PimMailboxes>
    where
        B: PimMailboxList<Self::Vocab>,
    {
        self.run(|io| backend.mailbox_list(io, counts))
    }

    /// Creates a mailbox ([`PimMailboxCreate`]).
    fn pim_mailbox_create<B>(
        &mut self,
        backend: &mut B,
        name: &str,
        parent: Option<&str>,
    ) -> Result<(Option<String>, String)>
    where
        B: PimMailboxCreate<Self::Vocab>,
    {
        self.run(|io| backend.mailbox_create(io, name, parent))
    }

    /// Renames a mailbox ([`PimMailboxRename`]).
    fn pim_mailbox_rename<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        name: &str,
    ) -> Result<(Option<String>, String)>
    where
        B: PimMailboxRename<Self::Vocab>,
    {
        self.run(|io| backend.mailbox_rename(io, mailbox, name))
    }

    /// Deletes a mailbox ([`PimMailboxDelete`]).
    fn pim_mailbox_delete<B>(&mut self, backend: &mut B, mailbox: &str) -> Result<String>
    where
        B: PimMailboxDelete<Self::Vocab>,
    {
        self.run(|io| backend.mailbox_delete(io, mailbox))
    }

    /// Lists a page of envelopes ([`PimEnvelopeList`]).
    fn pim_envelope_list<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        page: u32,
        size: Option<u32>,
        attachment: bool,
    ) -> Result<PimEnvelopes>
    where
        B: PimEnvelopeList<Self::Vocab>,
    {
        self.run(|io| backend.envelope_list(io, mailbox, page, size, attachment))
    }

    /// Searches a page of envelopes ([`PimEnvelopeSearch`]).
    fn pim_envelope_search<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        search: &PimSearch<'_>,
        page: u32,
        size: Option<u32>,
        attachment: bool,
    ) -> Result<PimEnvelopes>
    where
        B: PimEnvelopeSearch<Self::Vocab>,
    {
        self.run(|io| backend.envelope_search(io, mailbox, search, page, size, attachment))
    }

    /// Reads a message ([`PimMessageGet`]).
    fn pim_message_get<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        id: &str,
        seen: bool,
    ) -> Result<PimMessage>
    where
        B: PimMessageGet<Self::Vocab>,
    {
        self.run(|io| backend.message_get(io, mailbox, id, seen))
    }

    /// Adds a message to a mailbox ([`PimMessageAdd`]).
    fn pim_message_add<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        message: &[u8],
        flags: &[PimFlag],
    ) -> Result<Option<String>>
    where
        B: PimMessageAdd<Self::Vocab>,
    {
        self.run(|io| backend.message_add(io, mailbox, message, flags))
    }

    /// Copies messages ([`PimMessageCopy`]).
    fn pim_message_copy<B>(
        &mut self,
        backend: &mut B,
        from: &str,
        to: &str,
        ids: &[&str],
    ) -> Result<PimMessagesDone>
    where
        B: PimMessageCopy<Self::Vocab>,
    {
        self.run(|io| backend.message_copy(io, from, to, ids))
    }

    /// Moves messages ([`PimMessageMove`]).
    fn pim_message_move<B>(
        &mut self,
        backend: &mut B,
        from: &str,
        to: &str,
        ids: &[&str],
    ) -> Result<PimMessagesDone>
    where
        B: PimMessageMove<Self::Vocab>,
    {
        self.run(|io| backend.message_move(io, from, to, ids))
    }

    /// Deletes messages, trash first ([`PimMessageDelete`]).
    fn pim_message_delete<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        ids: &[&str],
        trash: Option<&str>,
    ) -> Result<Option<PimMessagesDeleted>>
    where
        B: PimMessageDelete<Self::Vocab>,
    {
        self.run(|io| backend.message_delete(io, mailbox, ids, trash))
    }

    /// Submits a message through `sender`, else `storage`, and adds its
    /// copy to `storage` ([`pim_message_send`]).
    fn pim_message_send<S, T>(
        &mut self,
        sender: Option<&mut S>,
        storage: Option<&mut T>,
        message: &[u8],
        copy: Option<(&str, &[PimFlag])>,
    ) -> Result<PimMessageSendOutput>
    where
        S: PimSubmit<Self::Vocab>,
        T: PimSubmit<Self::Vocab> + PimMessageAdd<Self::Vocab>,
    {
        self.run(|io| pim_message_send(io, sender, storage, message, copy))
    }

    /// Adds flags to messages ([`PimFlagAdd`]).
    fn pim_flag_add<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        ids: &[&str],
        flags: &[PimFlag],
    ) -> Result<PimFlagged>
    where
        B: PimFlagAdd<Self::Vocab>,
    {
        self.run(|io| backend.flag_add(io, mailbox, ids, flags))
    }

    /// Removes flags from messages ([`PimFlagRemove`]).
    fn pim_flag_remove<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        ids: &[&str],
        flags: &[PimFlag],
    ) -> Result<PimFlagged>
    where
        B: PimFlagRemove<Self::Vocab>,
    {
        self.run(|io| backend.flag_remove(io, mailbox, ids, flags))
    }

    /// Replaces the flags of messages ([`PimFlagSet`]).
    fn pim_flag_set<B>(
        &mut self,
        backend: &mut B,
        mailbox: &str,
        ids: &[&str],
        flags: &[PimFlag],
    ) -> Result<PimFlagged>
    where
        B: PimFlagSet<Self::Vocab>,
    {
        self.run(|io| backend.flag_set(io, mailbox, ids, flags))
    }

    /// Reads the auto-reply ([`PimVacationGet`]).
    fn pim_vacation_get<B>(&mut self, backend: &mut B) -> Result<PimVacation>
    where
        B: PimVacationGet<Self::Vocab>,
    {
        self.run(|io| backend.vacation_get(io))
    }

    /// Changes the auto-reply ([`PimVacationSet`]).
    fn pim_vacation_set<B>(
        &mut self,
        backend: &mut B,
        patch: PimVacationPatch,
    ) -> Result<PimVacation>
    where
        B: PimVacationSet<Self::Vocab>,
    {
        self.run(|io| backend.vacation_set(io, patch))
    }
}

impl<R: Run> PimRun for R {}
