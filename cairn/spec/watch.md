---
cairn: spec
capability: watch
status: current
---

# Watch

Following a collection for as long as the host lets it: a binding's watch on a lent session, and the retry that keeps it alive.

### Requirement: A binding watches a collection on a lent session

A binding SHALL watch one collection (`PimWatch::watch`, `PimWatchLocal` for futures that are not `Send`) on the session its caller lends, from a cursor the caller lends and keeps (`Option<Cursor>`). It SHALL emit `PimWatchSession::Watching` once the collection is read, then each batch of changes as `PimEvent::Changes`, in order, and SHALL move the cursor once a batch is emitted, so that the cursor accounts for every change handed over however the watch ends. Given no cursor it SHALL read the collection and set the cursor, emitting no change; given a cursor the backend no longer follows from, it SHALL read the collection again without failing for it, and SHALL emit the difference when the ids of the old cursor still name the same items (an expired JMAP state, a DAV sync token), or take the reading as a new cursor and emit nothing when they do not (an IMAP mailbox recreated under another UIDVALIDITY). A failure from the network SHALL be coded `disconnected`. The watch SHALL own no stop flag: the host ends it by interrupting the binding's wait, and it SHALL return `Ok`.

What the watch follows SHALL be given by `PimWatchParams`: the collection, `poll` (read again on that interval instead of waiting for the server) and `idle` (how long one wait for the server lasts before it is renewed, the binding's default when `None`, ignored by a binding whose wait needs no renewal and when polling).

A change SHALL be keyed by the backend's id: `Added`, `Removed` (deleted or moved away), `Edited`, and `FlagsAdded` or `FlagsRemoved` with the flags.

#### Scenario: A batch before a failure
- GIVEN a watch that emitted a batch then lost its connection
- WHEN it fails
- THEN the batch was handed over and the cursor accounts for it

#### Scenario: An expired cursor
- GIVEN a cursor the backend no longer follows from, whose ids still name the same items
- WHEN the watch starts
- THEN it reads the collection again and emits what differs, and does not fail

#### Scenario: A collection recreated
- GIVEN an IMAP cursor whose mailbox was recreated under another UIDVALIDITY
- WHEN the watch starts
- THEN it reads the mailbox again as its new cursor, emits no change, and does not fail

### Requirement: A watch retries by the code of its failure

`pim_watch` (`pim_watch_local`) SHALL run a binding's watch on an endpoint (`PimEndpointWatch`, which opens the session when none is kept and closes it after a failure as a capability does), through `PimRun::watch` or `PimRunAsync::watch` on an app, whose events module is handed the events. Each try SHALL open the session, the secret read from the memo or resolved there, emit `PimWatchSession::Opened`, and run the watch from the cursor. After a failure it SHALL emit `PimWatchSession::Lost` with the error and the delay, then sleep that delay before the next try. The delay SHALL start at `PimWatchOptions::floor`, double at each failure up to `ceiling`, and return to the floor after a session that lived `healthy` or more. The defaults SHALL be 2 s, 300 s and 60 s.

The step after a failure SHALL be decided by its code: `unsupported` SHALL stop the watch, the error returned; a failed opening SHALL keep the cursor; a failure while watching coded `disconnected`, `rate-limited` or `busy` SHALL keep it; any other SHALL drop it, so that the next try takes a new reading. The watch SHALL return `Ok` when the host interrupts a sleep.

A host stop during the opening is coded `disconnected` and yields one `Lost` event before the interrupted sleep ends the watch. A refused secret (`secret`, from a refusal or from a failing secret command) is a failed opening: it SHALL be retried with the same backoff, for ever.

#### Scenario: A lost connection
- GIVEN a watch whose connection drops
- WHEN it fails coded `disconnected`
- THEN `Lost` is emitted, the cursor is kept, and the next try resumes from it after the delay

#### Scenario: A refusal while watching
- GIVEN a watch failing coded `backend`
- WHEN it fails
- THEN the cursor is dropped and the next try reads the collection again

#### Scenario: An unsupported watch
- GIVEN a backend not watching
- WHEN it fails coded `unsupported`
- THEN `pim_watch` returns that error and emits no `Lost`

#### Scenario: A healthy session
- GIVEN a session that lived `healthy` before failing
- WHEN the watch emits `Lost`
- THEN its delay is the floor

### Requirement: The connection lost has its own code

`PimErrorCode::Disconnected` (32, `disconnected`) SHALL tell that the connection to the backend was lost: the stream ended, the network failed or a command timed out.

#### Scenario: A stream ended
- GIVEN a watch over a stream the server closes
- WHEN the watch fails
- THEN its error is coded `disconnected`
