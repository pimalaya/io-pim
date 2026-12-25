---
cairn: tasks
change: a-sync-on-endpoints
---

# Tasks

- [x] Prototype on IMAP and CardDAV with io-pimdir's engine unchanged (neverest-sandbox, 2026-12-25)
- [x] The owner reads the proposal and answers its three questions (2026-12-25)
- [x] io-pim: `PimSync` and its endpoint trait, in both variants; the body requests
- [ ] io-pim: `PimMessagesDone::ids`, and io-imap answering `COPYUID` in it (Android's moves)
- [x] io-imap: QRESYNC on demand at the opening, the mailbox selected kept by the session, `PimSync`
- [x] Neverest: IMAP on it, compared with v1.0.0 on a local Stalwart (120 and 1,100 messages, 14 runs: same commands, reports, stores and servers, same speed)
- [ ] Neverest: measured on a large mailbox of a test account
- [x] io-webdav: `PimSync` for CardDAV and CalDAV; Neverest's DAV on it, compared with v1.0.0 on a local Radicale and Stalwart
- [ ] The contract settled with the owner
- [ ] io-http: pacing (R7), a change of its own
- [ ] io-gmail, io-msgraph, io-gcal, io-gpeople: `PimSync`, each with its Neverest connector deleted
- [ ] Android on `PimSync`
- [ ] Carillon's polling loops
- [x] Spec of the contract folded (cairn/spec/sync.md), log written
