---
cairn: tasks
change: watch-on-events
---

# Tasks

- [x] Owner brainstorm (2026-12-22)
- [x] `PimEvent`, `PimChange`, `PimWatchSession`, `PimWatchParams`, `PimWatchOptions` (src/watch.rs)
- [x] `PimWatch`, `PimWatchLocal`, `PimEndpointWatch`, `PimEndpointWatchLocal`
- [x] `pim_watch`, `pim_watch_local`: retry decided by code, doubling delay
- [x] `PimRun::watch`, `PimRunAsync::watch`
- [x] `PimErrorCode::Disconnected`
- [x] Unit tests: resume after a lost connection, new reading after a refusal, unsupported stops, delay doubling and reset
- [x] Fold delta.md into spec/watch.md, log entry
