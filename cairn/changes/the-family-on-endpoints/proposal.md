---
cairn: change
id: the-family-on-endpoints
status: active
created: 2026-12-20
---

# The family on endpoints

## Why

Himalaya (branch `coroutine-v2`) is the reference: an `app!` catalogue, each account's blocks translated into an ordered `PimBackends` of io-pim-backends' `Backend`, every unified command run through `PimRun`, every raw command on a `PimEndpoint` session, the pimdir store as one more backend. The owner asked on 2026-12-20 to align six applications on it: Cardamum, Calendula, Carillon, Neverest, the Android app and Ortie. The others (unfog, comodoro, mml, sirup, linux, himalaya-tui, tcal, tcard) come later, with the owner.

This change is the plan only: one section per application, then the library actions grouped, since several applications ask the same thing of the same library. Each application and each library gets a change of its own in its own cairn when its work starts. Nothing here was built: the facts come from six read-only surveys of 2026-12-20 and from reading io-pim, io-pim-backends, io-pimdir and Himalaya.

## What the six applications have today

| Application | Branch | Own layer the model replaces | Blocked by |
|---|---|---|---|
| Ortie | `coroutine-v2` on origin | none, no PIM | nothing |
| Cardamum | `coroutine-v2` | src/shared/client.rs (1,029 lines, a six-arm match per verb), six adapters and their openers (about 6,900 lines), three `app!` catalogues | no contacts in io-pim, no binding for CardDAV, vdir, People |
| Calendula | `coroutine-v2` | src/shared/client.rs (1,051), six adapters (about 5,900 production lines), two `app!` catalogues | no calendar in io-pim, no binding for CalDAV, vdir, Google Calendar |
| Carillon | `coroutine-v2`, lock of 2026-12-14 | ten backend files each opening, keeping and reopening a session by hand, its own net and time modules | no watch capability, six of its ten backends without a binding |
| Neverest | `coroutine-v2`, lock of 2026-12-14 | src/client.rs (1,441, an enum with one match per method), seven connectors (about 21,000 lines), its own pool | no sync capability, the bindings lack the sync facts |
| Android | `coroutine-v2`, lock of 2026-12-14 | `MailSession` and `ImapState` reopening by hand, its own HTTP layer and throttle | a net module that cannot open what the bindings ask, no sync capability, no contacts, calendar or tasks binding |

## What the session model already answers for watch and sync

The owner's direction of 2026-12-20: watch and sync depend on the runtime (async, parallel, jobs), the sessions were designed for that, and both must be built on them. Read against the code, the model answers this much:

1. **State lives in a value the caller owns.** A binding's session (`PimBackend::Session`) is kept by `PimEndpoint` and lent `&mut` to each call. A watch cursor or a sync round is such a value too, in the session or lent beside it: io-imap's `imap_mailbox_watch` already takes `state: &mut Option<ImapMailboxWatchState>` and survives a drop.
2. **A call returns.** A wait is a call that returns at the first change, at its deadline or when the host interrupts it, the protocol's waiting state left in the session: `imap_mailbox_watch` already returns `Some(ImapIdling)` with the IDLE still running. The endpoint's in-use mark covers a wait dropped half-way. No coroutine lives across two calls.
3. **The application picks the runtime.** `PimRun` on a blocking thread, `PimRunAsync` on a task, the same binding code under both (each capability has a `Send` trait and a `Local` twin). Carillon's thread per account and a tokio daemon are the same code.
4. **Parallelism is one client per worker.** `PimClient` is an app and its backends; `PimPool` lends clients to threads or tasks and opens one when none is idle. A pool taken by N workers opens at most N clients, so the number of workers is the connection budget: Neverest's `connection_budget` needs no cap in the pool.
5. **Several sessions of one account are several endpoints.** Himalaya keeps a raw IMAP client apart from the unified one and shares one memo between them (`session_memo`, himalaya src/session.rs). Carillon's IMAP watch beside its envelope reader, and its JMAP rounds beside its event stream, are that shape.
6. **The lifecycle is three verbs.** `open` ahead of any call (Neverest's eager credential check), `keep` when idle, `close` at the end; a lost session is closed and the next call opens another. Backoff, `session-opened` and `session-lost` events stay the application's.
7. **Secrets are the configuration's.** A raw value or a command, resolved once into the memo of the account; when to clear the memo is the application's choice (Himalaya clears it after any failed command). A daemon clearing it at each reconnect keeps Carillon's rule of a credential resolved per attempt.

What the model does not answer yet, each a library action below: a blocked wait ended from another thread, a throttle shared by the clients of a pool, a body streamed to a file instead of returned whole, a secret refused during a capability (not at the opening), and a catalogue without a process module.

## Rulings asked of the owner before the work starts

- **R1. Routing.** Cardamum and Calendula run every verb on the single backend `auto` picks and refuse what it lacks (Calendula's spec: "auto SHALL NOT skip a backend for a capability it lacks", ids not being interchangeable between a vdir and a server). `PimBackends` runs a capability on the first backend serving it. Himalaya took the fall-through on 2026-12-20. For contacts and calendars I recommend against it: an id read on the vdir would be written on the server. Proposed: these two applications build a `PimBackends` of the one backend picked, so the model holds and v1 behaviour too.
- **R2. One enum or one per domain.** io-pim-backends' `Backend` gains the new bindings (recommended: one enum, every capability trait having a refusing default, so a mail binding costs an empty impl per new trait), or each domain gets an enum of its own.
- **R3. JMAP and Graph serve three domains on one session.** Recommended: one configuration type per domain (`JmapPimConfig` carries mail-only fields: identity, drafts and sent ids) over the one session type each crate already has (`JmapClientState`, `MsgraphSession`), so Carillon and Neverest hold one session for mail, contacts and calendars of an account.
- **R4. Capability names and notes.** Detailed in cairn/changes/contacts-and-calendars (rulings C2 and C3): io-pim takes the keys Cardamum and Calendula print, so no key changes, and their notes are cut to 50 characters, so the detail text does.
- **R5. Every table in every build.** Both applications compile the six tables whatever the features so `--help` reads the same; io-pim compiles a binding's rows with the binding (ruling of 2026-12-17 for Himalaya). Recommended: follow Himalaya.
- **R6. Watch and sync capabilities in io-pim.** The ruling of 2026-11-30 kept search out of io-pim and the contract trial of 2026-12-01 was shelved because sync did not fit twelve verbs. The direction of 2026-12-20 reopens it on the session model. To confirm: watch and sync verbs become capabilities of io-pim (modules of their own, served by the bindings), not code of each application.
- **R7. Where the throttle lives.** Written twice today (Neverest src/throttle.rs 1,175 lines, Android client/throttle.rs 1,861), in no library. By the family rule (pluggable behaviour is a coroutine break, never a strategy trait) it is a request a binding yields before an HTTP exchange and after a 429, answered by a host module holding the state the clients of a pool share. To rule, with its home (io-http or a crate of its own).
- **R8. The engine.** io-pimdir's engine keeps its own contract (`PimdirCoroutine`) through this change; moving it onto io-free is io-pimdir 2.0.0, after Neverest and Android run on endpoints. To confirm.

### Owner answers, 2026-12-20

- R1: aligned on Himalaya. Cardamum and Calendula build ordered backends and a capability runs on the first serving it; their spec line "auto SHALL NOT skip a backend for a capability it lacks" goes, a visible change of their behaviour to log.
- R2: one `Backend` for everything; an application narrows the domains it gets by cargo features.
- R3: asked again with an example (same question as C4 of contacts-and-calendars).
- R4: settled by C2 and C3; pimdir STORAGE Annex B is the base to reassess against (it names the writes only).
- R5: aligned on Himalaya, a build shows the rows of the backends it compiles.
- R6: not as written. Sessions are no capability: `PimSessionOpen` is a trait of the binding, outside `PimCapability`, and `PimEndpoint`, `PimClient`, `PimPool` are the ways to run it in series, in parallel, in jobs or on threads. Watch and sync are to be modelled the same way, not as capabilities. To restate with an example.
- R7, R8: asked again with an example.

Second round, the same day:

- R3: one configuration per binding serving every domain compiled (`JmapPimConfig` with optional mail options), one session per account.
- R4: the v1 keys stay; their alignment on pimdir STORAGE Annex B waits for the next major of Cardamum and Calendula.
- R6: decided by use, from how Himalaya runs its sessions; Claude reports the decision to the owner on 2026-12-21.
- R7: the pacing is a request in io-http's layer, transparent to bindings and applications: an application that wants no pacing writes nothing.
- R8: the engine follows Himalaya's model: `app!` takes groups and requests, so a store is a `sql` group with a module per engine (SQLite for pimdir and Android, PostgreSQL for the server), and the sync decomposes into the standard groups (net, fs, time) through the bindings. Enumerate, fetch and push are calls on the binding, not yields of their own.

## Plan per application

### Ortie

No PIM: Ortie is the token broker the other applications call as a secret command. It is already on one `app!` catalogue.

1. Relock on the pushed heads (eight crates 1 to 4 commits behind, all additive: `SecretResolver::forget`, `HttpLayer::handles`, `TimeWall`).
2. Follow pimalaya-cli once its uncommitted work of 2026-12-20 is released (check events, capability backends); Ortie is on 0.8.0.
3. Nothing else. Its release goes with the family's.

### Cardamum

1. Wait for the contacts domain in io-pim (L1) and the bindings (L2: CardDAV, vdir, People, JMAP contacts, Graph contacts, pimdir contacts).
2. One `app!` catalogue in place of three (src/boot.rs, src/net.rs, src/vdir/app.rs), one network profile per backend as Himalaya numbers them.
3. src/config/pim.rs: the account's blocks translated by hand into `PimBackends`, per R1.
4. The unified commands on `PimRun`; delete src/shared/client.rs, src/backend.rs, src/session.rs, the six adapters and their openers, src/jmap/project.rs and src/jmap/error.rs (they move into the io-jmap binding). About 4,400 lines of src/shared stay: commands, outputs, composer, query parsing, receipts.
5. The raw commands (carddav, jmap, msgraph, gpeople, vdir, pimdir) on a `PimEndpoint` session kept in the session of the run, as Himalaya's `RawClient`: today each raw line of a REPL reconnects and runs the secret command again.
6. src/pimdir (6,340 lines): the backend moves to io-pimdir, the queue commands to the shared glue (L3); what only Cardamum prints stays.
7. Search on a backend that is not the store moves into the bindings (L3, the card twin of `pim_search_hit`), so io-pimdir stops being an unconditional dependency.
8. Gate: output parity with v1.0.0 on an offline corpus (vdir, pimdir), on a local Radicale and Stalwart, then on the Google, Microsoft and Fastmail test accounts with the owner's grant; spec fold (cairn/spec/commands.md and backends.md say "no aggregator") and log.

Kept as it is unless ruled: `etag` and `--if-match`, the pre-connect id checks, the credential-less `.well-known` probe, the link id of a queued add.

### Calendula

The twin of Cardamum, with these differences:

1. Calendar domain in io-pim (17 capabilities), bindings for CalDAV, vdir, Google Calendar, JMAP calendars, Graph calendars, pimdir calendars. VEVENT only: tasks are unfog's.
2. No raw `jmap` family; raw caldav, gcal, msgraph, vdir, pimdir on endpoint sessions.
3. src/shared/event (8,352 lines: field writing, recurrence expansion, agenda) is no backend code and stays whole. The pimdir adapter is the only one calling it (summary stand-in, pre-expanded window): that part needs a ruling when the calendar store backend is written, the stand-in being the application's `Event`.
4. Backend-specific parameters in the unified signature (`send_updates` for Google, `read` for Graph, the `uid` hint, `kind`) become fields of the capability's params that the other bindings ignore, or stay raw: to settle in L1.
5. The clock a binding reads (Graph's `today()`) becomes a `TimeWall` request.
6. Same gate, against v1.0.0.

### Carillon

1. **Relock first, it breaks today.** io-maildir's `MaildirIo` now requires `TimeWall`, `EnvPidGet` and `EnvHostnameGet`; `TimeYield` gained `Wall`, so the match of src/app/time.rs is no longer exhaustive, and the time module is in the catalogue only under `all(network, feature = "imap")` while Maildir needs it in every build. The rest of the drift is additive.
2. **Sessions on endpoints, mail first.** For imap, jmap, gmail, msgraph and maildir the bindings exist: Carillon's own configuration types become the bindings' `*PimConfig`, each account a `PimBackends`, each watcher thread a `PimClient`. Deleted: `connect` and `open` of every backend file, `ImapHost`, `HttpHost`, `MaildirHost`, `poll::retried`, `imap::retried_once`, the auth header builders. The backoff loop and the events stay. The arrival summary (subject, from, to, date) becomes the envelope capability; the second IMAP connection becomes a second endpoint sharing the memo (point 5 above).
3. **Watch as capabilities** (L1, R6): what Carillon has per backend today is three verbs: a baseline (collection to picture and cursor), the changes since a cursor (with "cursor expired, relist and diff", src/picture.rs and its three copies moving into the bindings), and a wait for a change (IMAP IDLE, JMAP event source; the others sleep on a `TimeSleep`). `imap_mailbox_watch` and `jmap_event_source_next` are the two long calls; they become the wait of their binding, returning per change.
4. **Interruption by the host.** Carillon's own net module (src/app/net.rs, 486 lines, reads cut into 1 s slices) and time module go once io-net-std's poller and `NetNotifier` end a wait from another thread (L5).
5. **Secrets per attempt**: the memo cleared at each reconnect; plus L1's fix for a bearer refused during a capability, since Gmail and Graph send nothing at the opening.
6. **Contacts and calendars** (caldav, carddav, gcal, gpeople, and the non-mail domains of jmap and msgraph) follow the bindings Cardamum and Calendula need, plus the changes verb on each. Alarm and birthday bodies are the item read of those domains.
7. **pimdir**: Carillon reopens a reader at each poll; it becomes the store backend's session once the store serves contacts and calendars, with a changes verb over the store's cursor.
8. Gate: the event stream of a scripted session identical to v1.0.0 per backend (IMAP on a local Dovecot and Stalwart, DAV on Radicale), then live with the grant.

### Neverest

Two stages, the engine untouched in the first (R8).

1. **Relock** on the pushed heads: additive, no break expected.
2. **Sessions and delegation.** `Pool` of `Client` becomes `PimPool` of `PimClient`, taken by the same worker threads; `Account::resolve_waiting` becomes `PimRun::open` on each backend with the memo shared across clients (`memo_mut`), a failure kept per endpoint as today. src/client.rs's enum goes: `pim_backend!` delegates. Every session gets `keep` and a polite `close` (today IMAP is never logged out).
3. **Sync verbs as capabilities** (L1, R6), read from `Client`'s methods: enumerate (a page or a delta since a checkpoint, answering `Listed`), heads, scope bound, body batches into sinks with the ids gone, writes answering what the engine needs (the new handle and revision of an add, the old to new ids of a copy or move, `If-Match`), `find_message`. The overlap with the mail capabilities is real but the existing ones drop those facts; whether the sync verbs extend them or stand beside them is L1's first design question.
4. **The connectors move into the bindings** (L2): imap 4,095 lines, gmail 5,085, msgraph 7,568, dav 2,104, gcal 1,717, gpeople 792. The IMAP session carries the selected mailbox and the round state (the binding re-SELECTs on every call today, which the ruling of 2026-11-30 left "for long-lived hosts": this is that host). `PimRemote` (src/sync/remote.rs, io-pimdir's `PimdirRemote`) is rewritten over the capabilities and stays Neverest's.
5. **Throttle** per R7, shared by the clients of a source; Gmail's shared run state (`GmailRun`) with it.
6. **A hung read**: the open change a-signal-cancels-a-hung-read is closed by L5's notifier.
7. Stage two, after R8: the engine on io-free, the sync runnable on `PimRunAsync`.
8. Gate: the replay and oracle suites of io-pimdir, Neverest's two-level tests, then the live suites on the test accounts (CI only, the owner's grant).

What stays Neverest's: the job scheduler and its collection gates, the `Pager`, progress events, send verdicts, the store lock.

### Android

1. **Relock**: source-compatible by reading (no removed or renamed API outside `pim`).
2. **A catalogue the bindings can run on.** Today `app!` holds net, body and random. Needed: a time module (the HTTP bindings ask `TimeIo`; waits go to Java through `Host::sleep`), a process module refusing every command (the endpoint bounds on `ProcessExec`, and Android has no secret command), and a net module opening what the bindings ask, `NetEndpoint::Tls` with ALPN and the TLS upgrade, through the Java `Transport` (it only serves `Tcp` and opens by URL through its own request today).
3. **One app per native call, one host per pass.** io-pim says a session runs only on the app that opened it; here the `App` is rebuilt in each native call over the Java `Transport`, which lives a pass and owns the sockets. To write down in io-pim's session spec as allowed: the host is what a session is bound to, the catalogue value is a view of it (L1).
4. **Mail sessions on endpoints**: `MailSession`, `ImapState::stale` and `reopen`, `ImapSession::connect` and `SmtpSession` go; the handle Java keeps for a pass is a `PimEndpoint` (or the `PimBackends` of the account). The secret is `Secret::Raw` from the account JSON; a refusal coded `Secret` reaches Java as today's 401 does, Java renews and replaces it.
5. **The verbs with a counterpart** on the capabilities: mailbox list, flag write, move, copy, remove, add, submit, message read.
6. **The sync verbs** with Neverest's (L1, L2), the bridge's own HTTP layer (410 lines) and throttle (1,861) replaced by io-http's layer and R7's throttle: this is the largest deletion and the riskiest step, the pacing having been tuned on real accounts.
7. **Contacts, calendars and tasks** on the bindings of Cardamum and Calendula; tasks (Google Tasks, Microsoft To Do, VTODO) are asked by Android alone among the six, so they come last.
8. **The store stays Java's** (platform SQLite, no store lock, owner decision of 2026-11-13): no `Backend::Pimdir`, the two engine pumps stay until R8.
9. Gate: the bridge's tests and the e2e suite; nothing on a device or a real account without the owner's grant. The app stays on `coroutine-v2` until the libraries are released (its deny.toml allows no git source on master).

## Library actions, grouped

### L0. Freeze the reference

- Himalaya: the in-flight work of 2026-12-20 committed (22 modified files, nine `path` patches), then the owner's order of that day (install check, integration tests, v3 parity, manual runs), then the squash-merge of `coroutine-v2` bottom-up.
- pimalaya-cli: src/account.rs and src/capability.rs are uncommitted and Himalaya reads them by path.
- io-pim and io-pim-backends: a first tag. Until then every application pins branches, and each lock drifts as Carillon's did in six days.

### L1. io-pim

| Action | Asked by |
|---|---|
| Contacts domain: 16 capabilities over shared collection types, error codes, per-item errors in listings (change contacts-and-calendars) | Cardamum, Carillon, Android, Neverest |
| Calendar domain: 17 capabilities, the same types, plus `online-meeting` and `send-updates` (change contacts-and-calendars) | Calendula, Carillon, Android, Neverest |
| Tasks domain | Android (unfog later) |
| Watch: baseline, changes since a cursor, wait for a change (R6) | Carillon |
| Sync: enumerate, heads, scope bound, body batches to sinks, writes answering ids and revisions, find by Message-ID (R6) | Neverest, Android |
| A secret refused during a capability is forgotten, as one refused at the opening is (src/endpoint.rs forgets only in `session_open`; Gmail and Graph send nothing there, so an expired bearer stays in the memo) | Carillon, Neverest, Android |
| Session spec: a session is bound to its host, not to the catalogue value | Android |
| Capability names and notes for the new domains (R4) | Cardamum, Calendula |

### L2. Bindings

| Library | Has | To add | Asked by |
|---|---|---|---|
| io-webdav | `WebdavSession`, no `pim` | `pim`: CardDAV and CalDAV configurations over the one session, discovery at the opening, changes by sync token | Cardamum, Calendula, Carillon, Neverest, Android |
| io-vdir | no session, no `pim` | `pim`: contacts and calendar, session `()` as io-maildir | Cardamum, Calendula |
| io-gpeople | `GpeopleSession`, no `pim` | `pim`: contacts, changes by sync token | Cardamum, Carillon, Neverest, Android |
| io-gcal | `GcalSession`, no `pim` | `pim`: calendar, changes by sync token | Calendula, Carillon, Neverest, Android |
| io-gtasks | no `pim` | `pim`: tasks | Android |
| io-jmap | `pim`, mail only | contacts (RFC 9610, JSContact projection moved from Cardamum), calendars, changes (`*/changes`), the event source as the wait | Cardamum, Calendula, Carillon, Android |
| io-msgraph | `pim`, mail only | contacts, calendars, To Do, delta links, the sync verbs | Cardamum, Calendula, Carillon, Neverest, Android |
| io-imap | `pim`, mail only | the watch as the wait, the sync verbs (UIDVALIDITY, MODSEQ, QRESYNC, COPYUID kept), a session carrying the selected mailbox | Carillon, Neverest, Android |
| io-gmail | `pim`, mail only | history as changes, the sync verbs, pacing through the throttle | Carillon, Neverest, Android |
| io-maildir | `pim` | changes by listing diff | Carillon |
| io-smtp | `pim` | the envelope stated by the caller, the unconfirmed verdict kept | Neverest, Android |

### L3. io-pimdir

- The store backend for contacts and calendars beside mail: the same `PimdirPimSession`, the collection kind in the configuration; the feature `pim` stops implying `mail` (Cardamum, Calendula, Carillon).
- The glue four applications copy (queue list, show, cancel, status, count, the index and search clients: 2,529 lines for show and cancel alone) moves into the library (Cardamum, Calendula, and Himalaya itself).
- The card and event twins of `pim_search_hit`, for the bindings holding raw items (Cardamum, Calendula).
- A changes verb over the store's cursor (Carillon).
- Later, R8: the engine on io-free, 2.0.0, the `pimdir` CLI out of the crate first (Neverest, Android).

### L4. io-pim-backends

One variant per new binding, each behind its feature (R2): `Carddav`, `Caldav`, `Vdir`, `Gpeople`, `Gcal`, `Gtasks`. Asked by every application but Ortie.

### L5. Hosts

- io-net-std: a wait ended from another thread (`NetWait` on a poller, `NetNotifier`, landed 2026-12-20 for the server): to use for a blocked read, replacing Carillon's sliced reads and closing Neverest's hung read.
- The throttle (R7): Neverest, Android.
- A body written to a file as it arrives, as a request a host answers (Android's `body` module is the precedent): Neverest, Android.

## Order

1. L0, the freeze. Ortie and the relocks of Carillon, Neverest and Android go with it: they need nothing else.
2. The rulings R1 to R8, and C1 to C5 of contacts-and-calendars: this unblocks Cardamum and Calendula, the io-pim work starting once Himalaya's review of 2026-12-20 has landed.
3. Carillon step 2 (mail sessions on endpoints): no library work, it proves the model on a daemon and feeds R6.
4. contacts-and-calendars: contacts first, then one binding end to end (CardDAV) with Cardamum on it; the others by repetition. Calendar and Calendula follow as the twins.
5. L1 watch with io-imap and io-jmap, Carillon step 3; then its other domains on the bindings of step 4.
6. L1 sync with io-imap, Neverest stage one on IMAP alone; the other connectors by repetition; Android behind it.
7. Tasks, then R8.

## Out of this change

unfog, comodoro, mml, sirup, linux, himalaya-tui, tcal, tcard; the retirement of io-free-hosts, pimalaya-stream, io-proxy, io-pim-account and io-google; Pimalaya Server (its own plan, server cairn/changes/the-server-on-io-free).
