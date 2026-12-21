---
cairn: change
id: contacts-and-calendars
status: landed
created: 2026-12-20
---

# Contacts and calendars

## Why

io-pim serves mail alone. Cardamum and Calendula cannot move onto endpoints (the-family-on-endpoints, L1) until io-pim names their capabilities, carries their types and routes them, and the bindings implement them. This change is the io-pim half: the contract, its declarations and its delegation. The bindings and the applications follow in changes of their own.

Read from the released applications on 2026-12-20, not invented:

- Cardamum 1.0.0 prints 16 capability keys, Calendula 1.0.0 prints 17, unfog prints the same shape for tasks: `<collection>.{list, create, create.id, update, update.description, update.color, delete}` and `<item>.{list, read, search, add, update, delete, update.if-match, delete.if-match}`, plus a few of their own (`card.search.sort`, `event.add.online-meeting`, `event.update.send-updates`).
- Their types are one shape: Cardamum's `Addressbook` and Calendula's `Calendar` are the same struct field for field (`id`, `name`, `description?`, `color?`, `default`), their diffs the same tri-state, and `Card` and `CalendarItem` the same raw item (`id`, collection id, `etag?`, `contents`), Calendula adding two fields its pimdir adapter alone fills.
- pimdir STORAGE Annex B names the writes of both domains (`contacts.card.add`, `calendar.item.add`, `collection.create`, ...).

## What changes

Built on 2026-12-21, amended by the two on-endpoints plans of Cardamum and Calendula, which override the first draft where they differ.

### One shape for every collection of raw items

A module `collection` holds the types both domains, and tasks after them, exchange: the collection (`PimCollection`: id, name, description, color, default), its creation (an id when the backend takes one, name, description, color, answering `PimCollectionCreated` with the id assigned), its update (name, description and color, each `None` to keep, the last two `Some(None)` to clear), its deletion; the raw item (`PimItem`: id, collection, etag, contents, summary), its listing (`PimItemListParams`: collection, skip, take; `PimItems`: items, `more`, errors, notes), its read, add, update, delete and search.

- **Contents or summary.** An item whose body is not local has no contents and carries what the store keeps of it (`PimItemSummary`: a card's or an event's). No iCalendar is built from a summary: it says that a series repeats but not how. A search hit carries both when the store holds both, since v1 shows the summary of a body its parser refuses, and a binding parses nothing.
- **Places.** `more` counts places, an unreadable item holding one; the error of a whole listing comes with the first page alone and has no id.
- **The contents read.** An update takes the contents its version was read with (`read`), which Graph needs to tell its own late change of a `changeKey` from a conflict.
- **Notes.** What a backend did beside what was asked is data, one `PimNote` per fact, the application wording the warning: a line left out, a property too long or kept, a JMAP member refused, a colour lost, exceptions skipped, a series left behind, a queue that does not decode, a write performed in part. A write failing after such a fact carries its notes too (`PimError::noted`, read by `PimError::notes`), as v1 logs them before it fails.

A binding reads and writes the item's contents as they are (vCard, iCalendar): parsing is the application's, as for a mail message. The JSContact and JSCalendar projections of JMAP, and Graph's and Google's JSON, convert inside their binding, as the JMAP mail binding builds a message.

### Two domains of capabilities over it

Each capability is a trait of its own (the routing needs one capability per method), sharing the types above:

- `contact`: `PimAddressbookList`, `PimAddressbookCreate`, `PimAddressbookUpdate`, `PimAddressbookDelete`, `PimCardList`, `PimCardGet`, `PimCardAdd`, `PimCardUpdate`, `PimCardDelete`, `PimCardSearch`.
- `calendar`: `PimCalendarList`, `PimCalendarCreate`, `PimCalendarUpdate`, `PimCalendarDelete`, `PimEventList`, `PimEventGet`, `PimEventAdd`, `PimEventUpdate`, `PimEventDelete`, `PimEventSearch`.

The calendar's own params carry the shared ones:

- The listing takes a component kind, any without one: the application lists VEVENT alone, and every kind when it looks for attendees before deleting a calendar. The kind is read before a page is cut.
- It takes one scope, a page, a window or a `UID` hint (`PimEventScope`), so that a window or a hint combined with a page cannot be written. The window is two UTC instants, the end excluded, with the zone the user reads dates in: pimdir compares by itself the items it lists by their summary, whose dates and floating times name no instant.
- An add takes the name of the resource, which Calendula derives from the `UID` for CalDAV, the binding making one up without.
- Add, update and delete take `send_updates: Option<PimSendUpdates>` (`All`, `ExternalOnly`, `None`), read by a binding declaring `event.update.send-updates`.
- A read answers a component of any kind, the application wording the refusal of a to-do.

The kind of a resource is read off its `BEGIN` and `END` lines, without a parser: `pim_component_kind` gives the first component other than a time zone. `pim_component_kind_may_hold` is what a filter calls: it keeps a resource mixing kinds for each of them, and one that does not read, so that the listing names it, as v1 does.

Tasks (VTODO) come later as a third domain, `task`, on the same types, for unfog and the Android app; `calendar.component.vtodo` belongs to it.

The online meeting is no parameter: Annex B carries it in the resource (`X-PIMDIR-ONLINE-MEETING:TRUE`), and a binding declaring `event.add.online-meeting` acts on it.

### Searches passed as written

A search carries the query as the user wrote it, its scope, the size and number of the page or the token of one, and an order of its domain; an event search adds the zone its days are read in. io-pim knows no query type. The answer (`PimItemHits`) gives the items, the page number, the token of the next page, whether the backend saw everything (`complete`) and the errors.

### Capabilities named as the applications print them

`PimCapability` gains one variant per key the two applications print, 33 in all, displayed exactly as they print it and read back (`FromStr`). No key changes for a user. The rule of the spec ("pimdir STORAGE Annex B's name without the domain word") already bends for mail, whose collection is `mailbox` where Annex B says `collection`; it is restated: the collection takes its domain's noun (`mailbox`, `addressbook`, `calendar`), the item its domain's noun (`message`, `card`, `event`), and the rest is Annex B's. Annex B's `calendar.item` covers events and to-dos; io-pim splits it into `event` and, later, `task`.

The argument capabilities are flat variants, as `SubmitCopy` is (`AddressbookCreateId`, `CardUpdateIfMatch`, `EventAddOnlineMeeting`, ...): an application checks them against the backend it picked before connecting, as Himalaya checks its search options.

### Errors

`PimErrorCode` gains the codes the two applications raise from a backend, named as they name them: `AddressbookNotFound`, `AddressbookDuplicate`, `CardNotFound`, `CardUnreadable`, `CardInvalid`, `CalendarNotFound`, `CalendarDuplicate`, `EventNotFound`, `EventUnreadable`, `EventInvalid`, and four shared by both: `PreconditionFailed` (an `If-Match` refused), `ItemDuplicate` (a UID the collection holds already), `BodyPending` (a store item whose body is not local yet) and `PageTokenInvalid` (a token the pimdir search does not read). The store's own codes (`store-busy`, `no-performer`, ...) need none: the store backend keeps its error as the origin (`PimError::originated`) and the application downcasts it, as Himalaya does for mail.

### Declarations and delegation

- Each binding declares its rows for the new capabilities in its `CAPABILITIES`, as for mail; a capability it does not declare is not implemented.
- The capability list macro gains the twenty capabilities, each row with its domain, so `PimEndpoint`, `pim_backend!`, `PimRun` and `PimRunAsync` carry them with no hand-written line; `PimNone` refuses them.
- A variant of `pim_backend!` names the domains it delegates after its type (`Carddav(PimEndpoint<CarddavConfig>: contact)`), mail alone when it names none, and refuses the others by itself. A binding implements the traits of those domains only, so the seven mail bindings change by no line, and `pim_unserved!` is not written. The traits are never gated by a feature.
- An override naming a backend that does not serve the capability is refused by the routing. It ran there before, opening a session for a call bound to be refused.

An enum whose variants all bound every trait would build too, the bounds being generic over the vocabulary, but calling `card_list` on it would not as soon as one variant is a mail binding. No default impl can cover those bindings: Rust has no specialization, and a blanket impl would forbid the bindings' own.

### What io-pim does not take

- **Card search over a listing.** Cardamum searches the backends other than the store by listing every card and matching it; that stays outside io-pim (no vCard parser in a `no_std` contract with no codec dependency). Each binding's `card_search` serves its own (ruling C5).
- **Pre-connect checks** (a CardDAV id refused before the secret is resolved, the vdir directory-name rule): the application's, as today.
- **Calendula's `windowed`** (the occurrences already read): an optimisation of the application, which goes.
- **The warnings of a connection** (a `.well-known` redirect moving the root off its origin or refused): met while a session opens, where no output carries them. Left to the bindings' own changes.

## Rulings asked

- **C1.** Shared `collection` types under two domains of traits, as above, versus fully separate types per domain. Recommended: shared, the applications' own types being already identical.
- **C2.** Names as the applications print them (no key changes) and the restated naming rule. Recommended.
- **C3.** Notes cut to 50 characters, as the spec requires since 2026-12-20: the detail column of `account capability` and the reasons of refusals change in Cardamum and Calendula (text, not keys nor codes). Their longer explanations move to their docs.
- **C4.** One configuration per domain over one session for JMAP and Graph (the-family-on-endpoints, R3), so `Backend` holds `JmapContacts`, `JmapCalendar` beside `Jmap`, or one configuration serving every domain. Recommended: one configuration per domain; the mail one carries identity, drafts and sent ids the others must not need.
- **C5.** Card search through io-pimdir's generic helper, as above.

### Owner answers, 2026-12-20

- C2, C3: accepted.
- C1, C4, C5: asked again with an example.
- C1: accepted. C4: one configuration per binding serving every domain compiled (the mail-only fields optional).
- C2 stands: the keys Cardamum and Calendula 1.0.0 print are kept. Aligning them on pimdir STORAGE Annex B (`remove` for `delete`, `calendar.item` for `event`, `collection.rename`) breaks v1 and waits for their next major (owner, 2026-12-20).
- C5: not through io-pimdir. First step: each binding serves its own card search by listing and matching; where the matcher lives is open (it parses vCard).
- From the-family-on-endpoints: one `Backend` for every domain, the application narrowing the domains by cargo features (R2); routing as Himalaya's, first backend serving (R1); rows of compiled backends only (R5).

## Order and coordination

1. This change: the contract, its declarations and its delegation, with unit tests by hand.
2. io-pimdir, before it relocks io-pim: `annex_b_name` in src/client/pim.rs matches `PimCapability` with no wildcard and must name the new writes. Himalaya, before its relock: `code` in src/error/pim.rs matches `PimErrorCode` the same way.
3. The bindings, each in its own library, CardDAV and CalDAV first against a local Radicale: they prove the shape.
4. io-pim-backends' new variants and the domains of the ones it holds.

No version bump is written here: io-pim has no release yet (the-family-on-endpoints, L0).
