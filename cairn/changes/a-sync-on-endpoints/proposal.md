---
cairn: change
id: a-sync-on-endpoints
status: active
created: 2026-12-25
---

# A sync on endpoints

For the owner to read before any code. It follows the decisions of 2026-12-24 (cairn/changes/the-family-on-endpoints/r6-c5.md) and a prototype run on 2026-12-25, neverest-sandbox, beside this repository.

## Why

Neverest talks to its servers through connectors of its own, about 21,000 lines, and Android through a second copy of part of them. Both reach the servers the bindings already reach for Himalaya, Cardamum, Calendula and Carillon. A binding cannot serve a sync today: no verb says what changed in a collection, or lists it whole page by page.

The algorithm is not in question. Merging, conflicts, resuming and the store stay in io-pimdir's engine, which does not move. This change moves the code that talks to servers.

## What the prototype showed

Real bindings, real endpoints, io-pimdir's engine and store unchanged, on a local Stalwart, IMAP and CardDAV:

- a first sync cut after two pages resumes where it stopped;
- with nothing changed, only deltas are asked;
- additions, deletions, flags, one move and card edits made on both sides end with both sides equal;
- a card edited on both sides is a conflict, neither version overwritten.

What it did not show: a scope, what arrives during a long round, a listing naming known items from the store, streamed bodies, two copies of one message, a renumbered mailbox, pacing, parallel sessions, calendars, any provider but Stalwart. Its contract is therefore smaller than the one below, which adds what Neverest's `Client` relies on today.

## What

### 1. One trait of the binding, `PimSync`

Beside `PimWatch`, not a capability (R6): no command routes to it, and a binding that cannot sync does not implement it. Two verbs, in a `Send` and a `Local` variant.

```rust
pub trait PimSync<V>: PimBackend {
    /// What this session can list while a round is open.
    fn heads(&self, session: &Self::Session) -> PimSyncHeads;

    /// One page: what changed since a checkpoint, or part of everything.
    async fn enumerate(&self, io: Io<V>, session: &mut Self::Session, params: &PimEnumerateParams<'_>) -> Result<PimEnumerated>;

    /// The bodies of a batch, each handed over as it is read; answers the ids gone.
    async fn fetch(&self, io: Io<V>, session: &mut Self::Session, params: &PimFetchParams<'_>) -> Result<PimFetched>;
}
```

`PimEndpoint` runs both, as it runs a watch: it opens the session, lends it with the configuration, and closes it after a failure. The prototype could not do this from outside io-pim, where the configuration and the session cannot be borrowed together.

**What is asked** (`PimEnumerateParams`): the domain and the collection, a page size, a scope of dates for mail, what the caller already holds, and one listing:

| Listing | Asks for |
|---|---|
| `Delta(checkpoint)` | what changed since |
| `Round(cursor)` | everything, one page at a time, from the start or resumed |
| `Head(..)` | what arrived since an open round began, so a long first sync shows new mail |

**What is answered** (`PimEnumerated`): a page, or a reason to start again (`CursorRejected`, `HeadRejected`, `NoHead`, `Renumbered`). A page carries its items, the ids gone, the next cursor, the checkpoint when the server gives it, and what limits what it proves: narrowed by a date filter, cut short by the server, items listed with an error.

**An item** carries its id, its flags, its revision when its contents can change, and what names it:

| Content | When |
|---|---|
| `Held` | the caller holds it already, so nothing more was read |
| `Header(bytes)`, size, attachment mark | mail |
| `Envelope(PimEnvelope)` | mail, where Graph gives no header |
| `Body(bytes)` | cards and events, named by their contents |

Checkpoints and cursors are bytes only the binding reads. No pimdir type appears: the application derives its summaries itself.

### 2. The writes stay the capabilities, two of them saying more

- **`PimMessagesDone` gains `ids`**, each old id with the new one when the server states it (IMAP `COPYUID`). io-imap reads it already and drops it. Without it the engine finds a moved message at the next listing of its target, which the prototype did, but two copies of one message can then be taken for each other.
- **Conditional writes need no new type.** `card.update.if-match` and its three siblings are declared today: `Full` is enforced by the server, `Partial` checked before the write (Graph's `changeKey`), `None` not at all (deleting a Google contact). The engine's adapter reads them.

### 3. Bodies written as they come

A binding hands a body over through requests of the host, never a callback: io-imap already has them (`ImapMessageBodies`: start, write, end) and Neverest already serves them from its store. The group moves to io-pim under a neutral name, bounded on `PimSync` alone, so an application that does not sync declares nothing. The prototype used a callback given whole bodies, so this part is unproven for the other bindings.

### 4. io-imap

- **QRESYNC enabled at the opening, on demand.** `ENABLE` is allowed before the first `SELECT` only. The prototype missed it at first, its mailbox list having opened the session, and every sync listed the mailbox whole again. An option of the configuration, off by default: it costs a round trip and changes what the server sends, which Himalaya does not want.
- **The session remembers the mailbox selected**, so that batches of bodies stop selecting it again.

### 5. Neverest

`PimRemote` becomes an adapter from `PimSync` and the capabilities to `PimdirRemote`; in the prototype it is one file for every backend and both domains. Connectors move one at a time, each deleted once its replacement passed the comparison. `Pool` becomes `PimPool`.

### 6. Pacing

Decided as R7: a request in io-http's layer, which bindings and applications do not see. IMAP and CardDAV need none to start. Gmail, Graph and Google wait for it: it is a change of its own in io-http, before step 5 of the order.

## Order

Each step ends with both versions of Neverest, v1.0.0 and the new one, run side by side on the same server, their stores and what they pushed compared. A difference is a bug unless the owner accepts it.

1. io-pim: `PimSync`, the endpoint, the body requests.
2. io-imap, then Neverest's IMAP on it.
3. io-webdav, CardDAV then CalDAV, then Neverest's DAV on it.
4. Stop and look: the contract is settled here, on the two backends furthest apart, before it is repeated.
5. Pacing, then Gmail, Graph, Google Calendar and Google People.
6. Android on the same bindings.
7. Carillon's polling loops, whose reading of what changed is a delta or a round.

## Risks

- **Regressions on real providers.** The connectors were tuned on real accounts, and a local server shows neither quotas nor quirks. Hence one connector at a time, and live runs on the test accounts with the owner's word each time.
- **A contract shaped by IMAP and DAV.** Graph and Gmail differ most (delta links, history, labels as collections). The table above was read from their connectors, but only step 5 proves it.
- **Large mailboxes.** Naming known items from the store and streaming bodies are what keeps Neverest fast. Step 2 is measured against v1.0.0 on a large mailbox.

## Out of scope

io-pimdir's engine on io-free (R8), a JMAP sync (Neverest has none), and the collections themselves (creating, renaming, roles), which are read against the existing capabilities at step 2.

## Decided on 2026-12-25

The owner accepted the proposal and its names, and asked for steps 1 to 3 at once, the merge of `coroutine-v2` following. What the code settled against the text above:

- **`PimMessagesDone::ids` waits.** It breaks every literal of the struct, and Neverest keeps its own move, which reads `COPYUID` already. Android's moves are the first to need it.
- **A session outlives a failed page.** Closing it, as a capability does, would reconnect after each refused collection. It closes once lost.
- **A fourth listing, `Items`**, names items by id: Neverest reads again what names a message it holds without a summary.
- **An item carries no body.** A card's comes through `fetch`, as a message's: one path, and none held whole by the listing. `Envelope`, for Graph, comes with Graph.
- **The body requests are io-pim's own**, `PimSyncBody`. io-imap keeps `ImapMessageBody` for its streamed APPEND.
- **A DAV page is one report**, the token of a truncated one being its cursor, so that a throttled report is sent again alone.
- **Neverest keeps `Client` and `Pool`**: only its IMAP and DAV clients moved. Its writes stay the libraries' commands, on the session of the endpoint.

Left to settle before the next backends: how a batch is planned by the sizes stored (Gmail, Graph), and pacing.

## Questions asked of the owner

1. **Order against the merge of `coroutine-v2`.** Recommended: merge first, sync on `master` after. The price is one more breaking release of the bindings.
2. **The name** `PimSync`, with `enumerate` and `fetch`.
3. **Gmail's and DAV's shortcut**: both can say which collections did not change before listing any. Recommended: a third verb, answering nothing by default, added at step 5 and not before.
