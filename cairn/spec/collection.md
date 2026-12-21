---
cairn: spec
capability: collection
status: current
---

# Collections

The collections of raw items contacts and calendars share: what their capabilities take and answer, whatever the items are.

### Requirement: Collections of raw items

io-pim SHALL hold, in its `collection` module, the types every domain of raw items exchanges: the collection, `PimCollection` (id, name, description, color, default), with the params and output of its listing, creation, update and deletion; the item, `PimItem` (id, collection, etag, contents, summary), with those of its listing, search, read, add, update and deletion. A creation SHALL take an id or none and answer the one the backend assigned. An update of a collection SHALL keep a field given as `None` and clear a description or a colour given as `Some(None)`. A binding SHALL carry the contents exactly as the backend stores them, or as it converts them from a format of its server's, unparsed by io-pim.

#### Scenario: A description cleared
- GIVEN an address book with a description and a colour
- WHEN `addressbook_update` runs with the description `Some(None)` and the colour `None`
- THEN the description is gone and the colour kept

### Requirement: An item without its body

An item whose body is not local, or cannot be read, SHALL have no contents, and carry what the store keeps of it as its summary (`PimItemSummary`), no contents being built from it. A search hit SHALL carry the summary beside the contents when the store holds both. A read SHALL always give contents, failing coded `BodyPending` when the body is not local.

#### Scenario: An event not downloaded yet
- GIVEN a store holding the summary of a weekly event and not its body
- WHEN `event_list` runs on it
- THEN the item has no contents, and its summary says that the event is a series

### Requirement: A page counts places

A page SHALL be cut over the places of a listing, and `PimItems::more` SHALL say whether places follow the page. A backend paging at its server or in its index SHALL give an item that cannot be read a place of its own, its error coming with the page holding it. A backend reading the whole collection to page it itself (CardDAV, vdir) SHALL give places to the items read alone, the error of every other coming with the first page. The error of an item SHALL name its id, or none when the backend cannot tell it. The error of a listing itself SHALL have no id and come with the first page alone.

#### Scenario: A card listed with an unreadable neighbour
- GIVEN an address book of three cards, the second of which the server answers unreadable
- WHEN `card_list` runs with a `take` of two
- THEN it returns the first card, one error naming the second card's id coded `CardUnreadable`, and `more`

### Requirement: What a backend did beside is data

An output SHALL tell what the backend did beside what was asked as a list of `PimNote`, one per fact and none worded for a user, except what a server or a store words itself; a write failing after such a fact SHALL carry its notes in its error (`PimError::noted`, read by `PimError::notes`), the origin the error had kept in them (`PimNoted`).

#### Scenario: A property too long for the server
- GIVEN a card whose `NOTE` People does not store whole
- WHEN `card_add` runs
- THEN the card is added and the output notes `TooLong("NOTE")`

#### Scenario: A series left behind
- GIVEN a server refusing the occurrences of a series it created, then its deletion
- WHEN `event_add` runs
- THEN it fails with the code of the first refusal, and its notes give the series left, with its id

### Requirement: A write gated on a version

The update and the deletion of an item SHALL take the version it must still have, or none, and fail coded `PreconditionFailed` when it has another. An update SHALL take, when the caller holds them, the contents that version was read with, so that a binding tells a version its server moved by itself from someone else's change.

#### Scenario: A version moved by its server
- GIVEN an event read, whose version its server then moved, its contents unchanged
- WHEN `event_update` runs with the version and the contents read
- THEN the binding finds the contents unchanged and writes

### Requirement: A search passed as written

A search SHALL carry the query as the user wrote it, io-pim knowing no query type, with a collection or none, the items per page or none, and the number of a page or the token of one, which wins. It SHALL answer the items, the number of the page (none for one a token reached that has none), the token of the next page, whether the backend saw every item it searched, and the error of each item it could not read. A clause the backend cannot search SHALL fail coded `SearchUnsupported`, a token it does not read `PageTokenInvalid`.

#### Scenario: A lagging index
- GIVEN a store whose index lags behind it
- WHEN `card_search` runs
- THEN the hits come with `complete` false
