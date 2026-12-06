---
cairn: log
change: borrow-the-message
landed: 2026-12-06
status: landed
---

# Borrow the message

The params of the mail capabilities borrow the message: `PimMailSubmitParams`, `PimMailMessageAddParams` and `PimMailSendParams` take a lifetime and hold `message: &'a [u8]`, and `pim_mail_send` hands the caller's bytes to the submission and to the addition of the copy, where it cloned the message once (src/mail/send.rs). With the same change in io-imap and Himalaya, a send with a filed copy holds two copies of the message through its upload, the caller's and the IMAP encoder's, where `coroutine-v2` held five.

The catalogue names each params type in brackets and without its lifetime, which `Pim`, `pim_impl!` and `pim_backend!` write: a macro cannot add a lifetime to a type captured as `ty`, and the alias `pim_impl!` reads cannot hold `'_`. Every params type of the catalogue thus takes exactly one lifetime; a capability whose params borrow nothing will need a marker, or another shape of entry, the day one is added.

Breaking for a backend or an application: the three types gain a lifetime, and params can no longer be stored as handed. The tests of the catalogue and of the send keep what their backends record in types of their own.

Capabilities moved: mail ("The message lent" added), catalogue ("Params borrowing what they carry" added).

Verified by tests/send.rs `a_send_hands_each_backend_the_bytes_of_the_caller`, seen failing on the previous code (the submission was handed a copy at another address), and by each suite with and without `std` (26 and 21 tests), `assert_send` holding on the trait method, the enum of backends and `pim_mail_send`.

No CHANGELOG entry: the repository has none, the crate being unreleased.
