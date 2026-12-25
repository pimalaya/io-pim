---
cairn: tasks
change: a-sync-on-endpoints
---

# Tasks

- [x] Prototype on IMAP and CardDAV with io-pimdir's engine unchanged (neverest-sandbox, 2026-12-25)
- [ ] The owner reads the proposal and answers its three questions
- [ ] io-pim: `PimSync` and its endpoint trait, in both variants; the body requests; `PimMessagesDone::ids`
- [ ] io-imap: QRESYNC on demand at the opening, the mailbox selected kept by the session, `PimSync`, `COPYUID` answered
- [ ] Neverest: the adapter, IMAP on it, compared with v1.0.0, measured on a large mailbox
- [ ] io-webdav: `PimSync` for CardDAV and CalDAV; Neverest's DAV on it, compared with v1.0.0
- [ ] The contract settled with the owner
- [ ] io-http: pacing (R7), a change of its own
- [ ] io-gmail, io-msgraph, io-gcal, io-gpeople: `PimSync`, each with its Neverest connector deleted
- [ ] Android on `PimSync`
- [ ] Carillon's polling loops
- [ ] Spec folded (cairn/spec/sync.md), log written
