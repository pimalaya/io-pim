---
cairn: log
change: apps-only-declare
landed: 2026-12-18
---

# Apps only declare

io-pim names every capability (`PimCapability`, `PimSearchOption`) and its level (`PimSupport`), and each binding declares its rows as `const` data (`PimCapabilities`). `pim_backends!` generates an application's enum of backends with every capability trait and `PimSession` by delegation, `DECLARED`, `LEFT_OUT` and `name()`; `PimSession` and `PimKept` keep a session across commands; `PimRun` runs the contract on an App; `pim_message_send` sends through a sender or the storage and files the copy; `PimError::originated` keeps the error a backend raised. The code landed on 2026-12-17 (b04f265), the seven bindings and Himalaya with it (Himalaya cbe28534), pinned and pushed.

Superseded in part by the-account-layer (2026-12-18): `pim_backends!`, `PimSession`, `PimKept`, `PimRun` and `pim_message_send` leave io-pim for io-pim-account or go, and that change's delta will remove "An application's backends as one enum", "A session opened, kept alive and lost", "Capabilities run on an App", "Needs checked before any I/O" and "A copy filed once" when it lands. The capabilities, their levels and the bindings' declarations survive.

Gate as recorded on 2026-12-17 in Himalaya's rebuild-from-a-flat-yardstick journal: parity local 1450/1456 (the six encoded-word differences of the 2026-12-15 ruling), HTTP 332/332, Stalwart partial 1079 identical and one harness-only difference, stopped by the owner; Himalaya 719 tests and the 18 clippy sets; io-pim 49 tests, clippy, both no_std builds; each binding's tests and clippy with `pim`. The full Stalwart pass was skipped on landing, as the-account-layer's order rules.

Capabilities moved: catalogue retired (its three requirements removed with the `Pim` trait, `pim_impl!` and the params types, deleted in d3e4ba1), pool retired (`PimPool` deleted in d3e4ba1), capability new ("Capabilities named and levelled", "A backend declares what it serves", "An application's backends as one enum", "Capabilities run on an App", "A failure kept whole"), session new ("A session opened, kept alive and lost"), mail ("Needs checked before any I/O", "A copy filed once" and "The message lent" rewritten for `pim_capability_support` and `pim_message_send`).
