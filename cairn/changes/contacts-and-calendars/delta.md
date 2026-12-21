---
cairn: delta
change: contacts-and-calendars
---

## ADDED Requirements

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

A page SHALL be cut over the places of a listing, an item that cannot be read holding one, and `PimItems::more` SHALL say whether places follow the page. The error of such an item SHALL name its id, or none when the backend cannot tell it. The error of a listing itself SHALL have no id, and an error tied to no place SHALL come with the first page alone.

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

### Requirement: Contact capabilities

io-pim SHALL declare, in its `contact` module, `PimAddressbookList`, `PimAddressbookCreate`, `PimAddressbookUpdate`, `PimAddressbookDelete`, `PimCardList`, `PimCardGet`, `PimCardAdd`, `PimCardUpdate`, `PimCardDelete` and `PimCardSearch`, each in a `Send` and a local variant over the `collection` types, each refusing with `Unsupported` by default. A card's contents SHALL be a vCard. A card search SHALL take an order, by title or by relevance, the second for a backend serving `card.search.sort`. The summary of a card SHALL give its `UID`, its full name and its addresses.

#### Scenario: A capability left to its default
- GIVEN a contacts binding implementing `PimCardAdd` empty
- WHEN `card_add` runs on it
- THEN it fails coded `Unsupported`

### Requirement: Calendar capabilities

io-pim SHALL declare, in its `calendar` module, `PimCalendarList`, `PimCalendarCreate`, `PimCalendarUpdate`, `PimCalendarDelete`, `PimEventList`, `PimEventGet`, `PimEventAdd`, `PimEventUpdate`, `PimEventDelete` and `PimEventSearch`, each in a `Send` and a local variant over the `collection` types, each refusing with `Unsupported` by default. An event's contents SHALL be an iCalendar. A read SHALL answer the item whatever its kind. An add SHALL take the name of the resource or none, a backend addressing items by a name the client chooses making one up without, another ignoring it. The writes of an event SHALL take `send_updates`, which a binding not declaring `event.update.send-updates` ignores. An event search SHALL take an order (newest first, oldest first, title, relevance) and the zone its days are read in.

#### Scenario: A to-do read
- GIVEN a calendar holding a to-do
- WHEN `event_get` runs with its id
- THEN it answers the to-do, the application saying it is no event

### Requirement: A listing of one kind

`event_list` SHALL take the kind of component it lists, or none for every one, and keep the items of that kind before cutting a page.

#### Scenario: A calendar holding a to-do
- GIVEN a CalDAV calendar holding one VTODO then one VEVENT
- WHEN `event_list` runs for events with a `take` of one
- THEN it lists the VEVENT alone, and `more` is false

#### Scenario: Every kind
- GIVEN the same calendar
- WHEN `event_list` runs without a kind
- THEN it lists both

### Requirement: A page, a window or an event

`event_list` SHALL take one scope: a page, a window or a `UID`, never two. A window SHALL be two instants in UTC, each optional, the end excluded, with the zone the user reads dates and floating times in; it keeps the items with an event starting in it or an occurrence overlapping it. A backend MAY answer items outside of the window or of another `UID`, the caller comparing, except the items it lists without contents and those it lists as errors, which it SHALL compare itself.

#### Scenario: An evening event of the last day
- GIVEN a user in New York listing the events up to 2026-12-21, and one starting that day at 21:00 there
- WHEN `event_list` runs with a window ending on 2026-12-22T05:00:00Z
- THEN the event is listed

### Requirement: A kind read off the lines

io-pim SHALL tell the kind of a calendar resource without parsing it, from the lines opening and closing its components: `pim_component_kind`, that of the first component directly under the calendar other than a time zone; `pim_component_kind_may_hold`, whether one of them is of a kind, also true for contents that do not read as an iCalendar, so that a listing keeps them for the caller to name.

#### Scenario: A resource cut short
- GIVEN a resource whose VTODO is never closed
- WHEN a binding filters it for events
- THEN `pim_component_kind_may_hold` answers true

## MODIFIED Requirements

### Requirement: Capabilities named and levelled

io-pim SHALL name every capability an application reaches as `PimCapability`, its search options as `PimSearchOption`, and print each as its application prints it: the collection by its domain's noun (`mailbox`, `addressbook`, `calendar`), the item by its domain's noun (`message`, `card`, `event`), the rest by pimdir STORAGE Annex B's name (`message.move`, `card.update.if-match`, `envelope.search.sort.newest-first`). A printed name SHALL read back as its capability, and each capability SHALL tell its domain (`PimDomain`: mail, contact, calendar). `PimSupport` SHALL give the level of a capability: `Full`, `Partial`, `Server` (left to what the server advertises once connected) or `None`, each but `Full` with its note. A note SHALL be a short reason or limit a user reads, 50 characters at most, naming no application and no RFC or section number, as an application prints it in a capability listing and as the reason of a refusal.

#### Scenario: A note read as a reason
- GIVEN a backend declaring `vacation` as `None("the auto-reply lives on the provider")`
- WHEN an application refuses `vacation` over it
- THEN the note reads as the reason, 50 characters at most, naming no application and no RFC

#### Scenario: A search option printed
- GIVEN the search option `SortNewestFirst`
- WHEN the capability `Search(SortNewestFirst)` is printed
- THEN it reads `envelope.search.sort.newest-first`

#### Scenario: A calendar key read back
- GIVEN the key `event.update.send-updates` that Calendula 1.0.0 prints
- WHEN it is parsed as a `PimCapability` and printed again
- THEN it reads the same

### Requirement: An application's backends as one enum

`pim_backend!` SHALL declare an enum of endpoints and implement on it every endpoint trait in both variants, the session's opening, closing and keeping, and `PimSupports`, each call handed to the variant held. A variant SHALL name after its type the domains it delegates, mail alone when it names none; a capability of another domain SHALL NOT be served by it, declared by its binding or not, and SHALL be refused coded `Unsupported` before its session opens, so that a binding implements the traits of its own domains only. The traits SHALL NOT be gated by a feature. A variant compiled out SHALL keep the type it names resolvable, aliased to `PimNone`, a configuration serving nothing. io-pim SHALL depend on no binding.

#### Scenario: A variant compiled out
- GIVEN an enum of two variants, the second under a `cfg` turned off and its type aliased to `PimNone`
- WHEN the crate builds
- THEN the enum serves every capability through the first variant

#### Scenario: A mail binding beside a contacts one
- GIVEN an enum of a mail binding implementing no contact trait and a contacts binding implementing no mail trait, its variant naming `contact`
- WHEN `card_list` runs on `PimBackends` of the mail binding then the contacts one
- THEN the contacts binding serves it and the mail one opens no session

### Requirement: Backends keyed and ordered, capabilities routed

`PimBackends` SHALL hold backends in the order of preference, each under a `BackendId` the user chooses. A capability SHALL run on the backend an override names for it, else on the first backend serving it (`PimSupports`), and SHALL answer `Unsupported` before any I/O when none does, or when the backend named does not serve it. A run routed by several capabilities (a deletion: trash then removal; a flag write: the six flag capabilities) SHALL take the first backend serving any of them, its override keyed by the first.

#### Scenario: A capability only the second backend serves
- GIVEN backends IMAP then Maildir, and a capability only Maildir declares
- WHEN the capability runs
- THEN Maildir serves it and IMAP opens no session

#### Scenario: An override
- GIVEN backends IMAP then Maildir, both declaring envelope listing, and envelope listing overridden to the Maildir's id
- WHEN envelopes are listed
- THEN Maildir serves the listing

#### Scenario: An override to a backend not serving
- GIVEN a contacts backend, and `card.list` overridden to an IMAP one
- WHEN `card_list` runs
- THEN it fails coded `Unsupported`, and no session is opened
