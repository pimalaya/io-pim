---
cairn: spec
capability: sync
status: current
---

# Sync

What a caller keeping a copy of a collection asks of a binding: the collection listed page by page, whole or as what changed, and the bodies of the items it lacks.

### Requirement: A binding lists a collection for a sync

A binding serving a sync SHALL implement `PimSync` (`PimSyncLocal` for futures that are not `Send`), beside its capabilities and named by none. `enumerate` SHALL answer one page of what `PimSyncParams` asks: a `Delta` since a checkpoint, a `Round` over everything in the scope from its start or a cursor, a `Head` of what arrived since an open round began, or `Items` named by id. Checkpoints and cursors SHALL be bytes only the binding reads. A binding that cannot answer a delta SHALL answer the first page of a round. It SHALL compare nothing and decide no conflict.

A page SHALL say what it proves, so that no absence is wrongly read as a deletion: whether it belongs to a round, whether dates narrowed it (with every id of the collection when the server lists them), whether the server cut it short, and the items listed with an error, a page naming one being past their change. A failure of one item SHALL be told in the page, any other SHALL fail it whole. A delta the server answers in several parts SHALL be several pages, the `cursor` of one being what the next `Delta` takes.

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

`fetch` SHALL read the bodies of a batch and hand each over in pieces through the requests of the `PimSyncBody` slot (start, write, end), holding none whole, and SHALL answer the ids the server no longer holds. An id neither handed over nor answered gone SHALL be one the caller asks again alone. A failure of the caller's storage SHALL come back as it failed. An application SHALL serve the slot with `PimSyncBodies` over its own `PimSyncBodySink`; one that does not sync SHALL have no module to declare.

#### Scenario: A message deleted since it was listed
- GIVEN a batch of three ids, one deleted since
- WHEN `fetch` runs
- THEN two bodies are handed over and the third id is answered gone

### Requirement: An endpoint runs a sync

`PimEndpointSync` SHALL run both verbs on the session a `PimEndpoint` keeps, opened when absent. Unlike a capability, a failure SHALL leave the session open unless it lost it: a refusal of one collection costs no reconnection to the next.

#### Scenario: A sync after a listing
- GIVEN an IMAP endpoint configured with QRESYNC, whose session a mailbox listing opened
- WHEN a delta is asked
- THEN it is answered on that session
