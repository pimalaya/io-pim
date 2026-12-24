---
cairn: spec
capability: watch
status: current
---

# Watch

Following collections for as long as the host lets it: a binding's watch on a lent session, and the retry that keeps it alive.

### Requirement: A binding watches collections on a lent session

A binding SHALL watch the collections it is given (`PimWatch::watch`, `PimWatchLocal` for futures that are not `Send`) on the session its caller lends, from a cursor the caller lends and keeps (`Option<Cursor>`). One that cannot follow them all on one session SHALL fail coded `unsupported`. It SHALL emit `PimWatchSession::Watching` once the collections are read, then each batch of changes of one collection as `PimEvent::Changes`, in order, and SHALL move the cursor once a batch is emitted, so that the cursor accounts for every change handed over however the watch ends. The cursor SHALL be the binding's alone: before failing, it SHALL take it away when the failure tells it no longer stands, and SHALL keep it otherwise. Given no cursor it SHALL read the collections and set the cursor, emitting no change; given a cursor the backend no longer follows from, it SHALL read the collection again without failing for it, and SHALL emit the difference when the ids of the old cursor still name the same items (an expired JMAP state, a DAV sync token), or take the reading as a new cursor and emit nothing when they do not (an IMAP mailbox recreated under another UIDVALIDITY). A failure from the network SHALL be coded `disconnected`. The watch SHALL own no stop flag: the host ends it by interrupting the binding's wait, and it SHALL return `PimWatchEnd::Interrupted`.

What the watch follows SHALL be given by `PimWatchParams`: the collections, each a `PimWatchCollection` (its `PimDomain` and its name), `poll` (read again on that interval instead of waiting for the server) and `idle` (how long one wait for the server lasts before it is renewed, the binding's default when `None`, ignored by a binding whose wait needs no renewal and when polling).

A batch SHALL be a `PimChanges`: the domain and the name of its collection, as the params give them, and its changes. A change SHALL be keyed by the backend's id: `Added`, `Removed` (deleted or moved away), `Edited`, and `FlagsAdded` or `FlagsRemoved` with the flags.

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

#### Scenario: Two collections on one session
- GIVEN a watch of a mailbox and an address book on a binding serving both
- WHEN a card arrives
- THEN one `Changes` naming the contact domain and the address book is emitted

### Requirement: A stale session is renewed

A binding whose session serves one request after another SHALL end its watch with `PimWatchEnd::Renew` rather than fail when a session that already served this watch went stale (a connection closed while it sat idle, a credential expired since), and SHALL fail when the session served nothing yet, so that a renewal never follows another without a reading between them. The endpoint SHALL then close the session and forget its secret, as it does of a secret refused while watching (`secret`). `pim_watch` SHALL open another session at once, resolve the secret again and resume from the cursor, emitting neither `Lost` nor `Opened`, the session counted as the same one by the backoff; the binding's `Watching` is emitted again. A renewal that fails to open SHALL be a lost session.

#### Scenario: A connection closed between two readings
- GIVEN a watch that read its collections, whose next reading finds the connection closed
- WHEN the binding ends with `Renew`
- THEN the secret is resolved again, `Watching` alone is emitted, and the watch goes on from its cursor without a delay

### Requirement: A watch retries after a failure

`pim_watch` (`pim_watch_local`) SHALL run a binding's watch on an endpoint (`PimEndpointWatch`, which opens the session when none is kept and closes it after a failure as a capability does), through `PimRun::watch` or `PimRunAsync::watch` on an app, whose events module is handed the events. Each try SHALL open the session, the secret read from the memo or resolved there, emit `PimWatchSession::Opened`, and run the watch from the cursor. After a failure it SHALL emit `PimWatchSession::Lost` with the error and the delay, then sleep that delay before the next try. The delay SHALL start at `PimWatchOptions::floor`, double at each failure up to `ceiling`, and return to the floor after a session that lived `healthy` or more. The defaults SHALL be 2 s, 300 s and 60 s.

A failure coded `unsupported` SHALL stop the watch, the error returned. `pim_watch` SHALL never move the cursor nor take it away. It SHALL return `Ok` when the host interrupts a sleep.

A host stop during the opening is coded `disconnected` and yields one `Lost` event before the interrupted sleep ends the watch. A refused secret (`secret`, from a refusal or from a failing secret command) is a failed opening: it SHALL be retried with the same backoff, for ever.

#### Scenario: A lost connection
- GIVEN a watch whose connection drops
- WHEN it fails coded `disconnected`
- THEN `Lost` is emitted, and the next try resumes after the delay from the cursor the binding left

#### Scenario: A refusal while watching
- GIVEN a binding taking its cursor away on a refusal
- WHEN its watch fails
- THEN the next try reads the collections again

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
