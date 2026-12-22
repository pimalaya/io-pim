---
cairn: change
id: watch-on-events
status: landed
created: 2026-12-22
---

# Watch on events

## Why

A watch is a long coroutine that has things to tell its application while it runs: a batch of changes arrived, the session was lost and will be tried again. Carillon v1 did it with IMAP-level requests of its own. With events in io-free (io-free cairn/changes/archive/events), the watch emits them without suspending, and the retry policy, which every watcher needs, lives once in io-pim. The design was settled with the owner on 2026-12-22 (cairn/changes/the-family-on-endpoints/r6-c5.md, last section).

## What

- src/watch.rs: `PimEvent` (`Changes(Vec<PimChange>)`, `Session(PimWatchSession)`), `PimChange` (`Added`, `Removed`, `Edited`, `FlagsAdded`, `FlagsRemoved`), `PimWatchSession` (`Opened`, `Watching`, `Lost { error, retry }`), `PimWatchParams` (collection, optional poll), `PimWatchOptions` (floor, ceiling, healthy; defaults 2 s, 300 s, 60 s).
- The binding traits `PimWatch` (Send futures) and `PimWatchLocal` (blanket over the first), on a lent session and cursor.
- src/endpoint.rs: `PimEndpointWatch` and `PimEndpointWatchLocal`, implemented on `PimEndpoint` over the session it keeps, closed after a failure as a capability's is.
- `pim_watch` and `pim_watch_local`: open, emit `Opened`, run the binding's watch, and after a failure decide by code whether to keep the cursor, take a new reading or stop, emit `Lost`, sleep a doubling delay.
- src/run.rs: `PimRun::watch` and `PimRunAsync::watch`, whose events reach the app's events module.
- src/error.rs: `PimErrorCode::Disconnected = 32`, kebab name `disconnected`.

## Constraints

1. The watch owns no stop flag: the host interrupts the wait, and the watch returns `Ok`.
2. A watch emits what it handed over before it fails: the cursor accounts for every change emitted.
3. The opening and the sleeps are the runtime's: the watch asks the secret command, the clock and the sleep through the vocabulary.

## Risks

- A host stop during the opening is coded `disconnected` and tried again once, yielding one `Lost` before the interrupted sleep ends the watch.
- A refused secret is retried with backoff, as Carillon v1 did, listed as a suspected bug in .lanes/on-endpoints/BUGS.md.
