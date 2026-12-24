---
cairn: change
id: a-watch-of-several-collections
status: landed
created: 2026-12-24
---

# A watch of several collections, renewed silently

## Why

The JMAP watch of Carillon, moved onto `pim_watch` on 2026-12-22, differed from its v1.0.0 on points the contract caused (cairn/changes/the-family-on-endpoints/handoff-2026-12-22.md). An account watching its mail, its contacts and its calendar opened three sessions and three event streams, `PimWatchParams` naming one collection and no domain. `pim_watch` dropped the cursor by the code of the failure, though only the binding knows whether it still stands, so io-jmap coded an expired credential `disconnected` to keep it. And a session gone stale between two readings, or a token expired, was told as a session lost, when v1 opened another one silently.

## What

- `PimWatchParams::collections`, each a domain and a name; `PimEvent::Changes` holds a `PimChanges` naming its collection. A binding that cannot follow them all on one session answers `unsupported`.
- The cursor is the binding's alone. A refused credential is coded `secret`.
- `PimWatchEnd::Renew`: the binding asks for a fresh session, which only the endpoint can open, its secret resolved again; `pim_watch` does it at once, telling nothing.

## Decided with the owner (2026-12-24)

The four points. The proposal put the silent retry in an option of `pim_watch`; it landed as the binding's answer, because v1 retried a failed reading, never a failed wait nor a session that had served nothing, and only the binding tells them apart.
