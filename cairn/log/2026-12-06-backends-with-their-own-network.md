---
cairn: log
change: backends-with-their-own-network
landed: 2026-12-06
status: landed
---

# Backends with their own network settings

Each backend of an application host connects with the network settings of its own configuration: io-free's `NetConnect` asks a `NetConnectTo { endpoint, profile }` (io-free's connect-profiles), pimalaya-stream's `NetHost` holds a TLS and a proxy per profile and upgrades a stream with the settings it was opened with, and io-smtp and io-imap carry the profile in their session options. Applications are io-free hosts using no std client: Himalaya's one host implements io-imap's `ImapClient`, and its send and file run on that host through `pim_mail_send`, `ImapPimBackend::with_session` taking the session Himalaya opened. A send asks capabilities, not roles: `pim_mail_send` and `pim_mail_send_check` take the application's backends in its order of preference, `PimMailSendRole` gone, `PimMailSendMissing` naming the capability alone.

Folded after capability-catalogue, as its delta asks: "Needs checked before any I/O" and "A copy filed once" in mail.md are this change's text, replacing the catalogue's, the scenarios of the catalogue's copy requirement replaced by this change's three. Checked against src/mail/send.rs: the first backend stating both `mail.submit` and `mail.submit.copy` serves a copy, else the first stating `mail.submit` submits and the first stating `mail.message.add` adds once sent; a send with no submitting backend fails `Unsupported`, a copy nobody files comes back `Unfiled`.

Capabilities moved: mail ("Needs checked before any I/O" and "A copy filed once" modified).

Verified by tests/send.rs (`one_backend_may_submit_and_add_the_copy`, `the_order_of_the_backends_decides_between_two_alike`, `a_filing_backend_serves_a_copy_before_an_earlier_submitter`, `a_copy_failing_after_the_send_is_reported_never_sent_again`, `a_copy_needs_a_filing_submitter_or_an_adding_backend` among them), each suite, and Himalaya's `--json` outputs and exit codes against its previous `coroutine-v2` head on Dovecot and Stalwart.

Left open: the live run on the Fastmail test account, on the owner's word.
