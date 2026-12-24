---
cairn: delta
change: a-watch-of-several-collections
---

## ADDED Requirements

### Requirement: A stale session is renewed

As folded in cairn/spec/watch.md: `PimWatchEnd::Renew` opens another session at once, silently, its secret resolved again.

## MODIFIED Requirements

### Requirement: A binding watches collections on a lent session

Formerly "A binding watches a collection on a lent session": several collections, each with its domain, the batches naming theirs, the cursor the binding's alone.

### Requirement: A watch retries after a failure

Formerly "A watch retries by the code of its failure": the code no longer decides of the cursor, `unsupported` still stops the watch.

## REMOVED Requirements

None.
