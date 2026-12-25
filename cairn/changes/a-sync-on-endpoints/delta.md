---
cairn: delta
change: a-sync-on-endpoints
---

Target: cairn/spec/sync.md, a new capability, and cairn/spec/mail.md.

## ADDED Requirements

### Requirement: A binding lists a collection for a sync

A binding serving a sync SHALL implement `PimSync` (`PimSyncLocal` for futures that are not `Send`), beside its capabilities and named by none. `enumerate` SHALL answer one page: a delta since a checkpoint, a page of a round over everything in the scope, or the head of an open round. Checkpoints and cursors SHALL be bytes only the binding reads. A page SHALL say whether it belongs to a round, and whether a filter, the server or an error kept items out of it, so that no absence is read as a deletion wrongly. A binding SHALL compare nothing and decide no conflict.

#### Scenario: A round resumed
- GIVEN a round cut after two pages
- WHEN `enumerate` is asked for the page after the last cursor
- THEN it answers the third page, and the first two are not listed again

#### Scenario: Ids renumbered
- GIVEN a checkpoint of an IMAP mailbox recreated since under another UIDVALIDITY
- WHEN a delta is asked from it
- THEN the answer is `Renumbered` and no item is said gone

#### Scenario: An item already held
- GIVEN a message the caller says it holds
- WHEN a page lists it
- THEN it carries its id and its flags, and its header was not read

### Requirement: Bodies are handed over as they are read

`fetch` SHALL read the bodies of a batch and hand each over in pieces through requests of the host, holding no message whole, and SHALL answer the ids the server no longer holds. An application that does not sync SHALL have no module to declare for it.

#### Scenario: A message deleted since it was listed
- GIVEN a batch of three ids, one deleted since
- WHEN `fetch` runs
- THEN two bodies are handed over and the third id is answered gone

### Requirement: An endpoint runs a sync

`PimEndpoint` SHALL run both verbs on the session it keeps, opened when absent and closed after a failure, as it does for a capability.

#### Scenario: A sync after a listing
- GIVEN an IMAP endpoint configured to sync, whose session a mailbox listing opened
- WHEN a delta is asked
- THEN it is answered by QRESYNC on that session

### Requirement: A copy or a move names the new ids

In cairn/spec/mail.md. `message_copy` and `message_move` SHALL answer, for each message reached, the id it got in the target when the server states it, and no id otherwise.

#### Scenario: Two copies of one message moved
- GIVEN an IMAP server with UIDPLUS and two messages of the same `Message-ID`
- WHEN both are moved
- THEN each old UID is answered with its own new one

## MODIFIED Requirements

None.

## REMOVED Requirements

None.
