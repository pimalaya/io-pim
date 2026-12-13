---
cairn: log
change: on-io-process
landed: 2026-12-13
status: landed
---

# On io-process

io-pim follows io-free's change the-core-knows-no-request (rulings of 2026-12-13): io-free keeps the coroutine machinery and defines no request, the process request moving to io-process. Nothing io-pim does changes; the paths it names moved.

`ProcessExec` and `ProcessCommand` come from `io_process` instead of `io_free::process`, and the command secret asks its program run through the extension trait `io_process::ProcessAsk` (src/secret/command.rs; src/secret/memo.rs names `ProcessExec` alone). The test host of tests/common/mod.rs takes `ProcessOutput` from io-process. The manifest takes io-process beside io-free, pinned by git in `[patch.crates-io]` as io-free is.

Breaking for an application naming `io_free::process` in a vocabulary holding the secrets' program runs: it names `io_process::ProcessExec`.

Tests: unchanged, 26 with `std` and 21 without (3 doctests ignored).

Capabilities moved: none (paths and dependencies only).

No CHANGELOG entry: the repository has none, the crate being unreleased.
