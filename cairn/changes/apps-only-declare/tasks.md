---
cairn: tasks
change: apps-only-declare
---

- [x] Owner rulings (2026-12-17): app = `app!` + `pim_backends!` + config `From` + input and output matching; conversion by hand, no serde; v3 output kept
- [x] Owner answers Q1 to Q4 of the proposal (2026-12-17)
- [x] delta.md written from the answers (2026-12-17)
- [x] io-pim: capability names and support levels, `pim_backends!`, session trait and kept strategy, account (per Q1), `PimRun` (2026-12-17)
- [x] Bindings: capability tables (io-imap, io-smtp, io-jmap, io-gmail, io-msgraph, io-maildir, io-mbox; pimdir in Himalaya), session trait where a session is kept (2026-12-17)
- [x] Himalaya: src/pim.rs and src/unified/capability.rs reduced to conversions and commands (2026-12-17)
- [x] Gate: Himalaya parity with v3 (local 1450/1456, HTTP 332/332, Stalwart partial 1079 identical, stopped by the owner), tests, clippy sets, no_std build of io-pim (2026-12-17); the full Stalwart pass skipped, superseded by the-account-layer (2026-12-18)
- [x] Spec folded (catalogue.md and pool.md replaced by capability.md and session.md), log written, landed as superseded in part by the-account-layer (2026-12-18)
