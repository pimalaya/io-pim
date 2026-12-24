---
cairn: log
change: a-watch-of-several-collections
landed: 2026-12-24
---

# A watch of several collections, renewed silently

`PimWatchParams` names several collections, each with its domain, and `PimEvent::Changes` holds a `PimChanges` naming its own, so an account serving mail, contacts and calendars is watched on one session. The cursor is the binding's alone: `pim_watch` no longer drops it by the code of a failure. A watch ends with a `PimWatchEnd`, `Interrupted` or `Renew`, the second opening another session at once and silently, its secret resolved again. BREAKING for a binding's `PimWatch` and for an application reading `PimEvent::Changes`. Capability moved: watch.
