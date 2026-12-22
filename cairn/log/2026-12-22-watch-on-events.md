---
cairn: log
change: watch-on-events
landed: 2026-12-22
---

# Watch on events

io-pim gains the watch: `PimWatch` is a binding's watch of one collection on a lent session and cursor, emitting `PimEvent` (`Changes`, `Session`) through io-free events, and `pim_watch` runs it on an endpoint, retrying after each failure with a doubling delay (2 s to 300 s, back at the floor after 60 s of health) and deciding by the failure's code whether the cursor is kept, dropped for a new reading, or the watch stopped. `PimRun::watch` and `PimRunAsync::watch` run it on an app whose events module is handed the events. `PimErrorCode::Disconnected` (32) tells a lost connection.

Known limits, in the spec as current truth: a host stop during the opening is coded `disconnected` and yields one `Lost` before the interrupted sleep ends the watch; a refused secret is retried with backoff for ever, as Carillon v1 did (listed as a suspected bug in .lanes/on-endpoints/BUGS.md).

Folded into spec/watch.md. The error code is specified there, no spec listing the codes.

Capability moved: watch (new). Consumers: Carillon on endpoints, then io-jmap's watch.
