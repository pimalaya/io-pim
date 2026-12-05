---
cairn: tasks
change: backends-with-their-own-network
---

- [x] Owner's rulings on the three questions (2026-12-05)
- [x] Owner: roles removed, check kept; one session; order of the steps
- [x] io-free: `NetProfile`, `NetConnectTo` (bcd83cc, f814e73)
- [x] pimalaya-stream: settings per profile, profile per stream (4af4e92, d23f936)
- [x] io-smtp and io-imap: profile in the session options (io-smtp d0d56b7, d3e57c4; io-imap 0f2ebe2)
- [x] io-pim: `pim_mail_send` and its check over the backends, no roles
- [ ] io-imap: `ImapPimBackend` taking an opened session
- [x] Himalaya: one io-free host implementing `ImapClient`, `ImapClientStd` unused (7471ab05)
- [ ] Himalaya: send and file on the one host, catalogue backends on it
- [ ] Each suite, Himalaya's `--json` outputs against the current `coroutine-v2` head
