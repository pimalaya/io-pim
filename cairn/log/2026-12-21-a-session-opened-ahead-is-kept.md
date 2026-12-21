---
cairn: log
change: a-session-opened-ahead-is-kept
landed: 2026-12-21
---

# A session opened ahead is kept

`PimEndpointSession::open` (and `PimRun::open`) keeps the session it opened until the next call or its closing, for a binding keeping none (`PimBackend::KEEP` false, SMTP) too, where it closed it at once. Himalaya's raw `smtp` commands run on that session; found by its parity run against v3, every one of them failing on a session already closed. A kept session reading as lost is opened again. Capability moved: session.
