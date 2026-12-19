---
cairn: change
id: the-account-layer
status: abandoned
created: 2026-12-18
---

# The account layer

Abandoned on 2026-12-19 for endpoints-by-delegation, which replaced its rulings 1, 2, 4, 5, 6 and 7 and its delta and carries rulings 3, 8 and 9; io-pim-account, its crate, is retired unpublished.

## Why

An application should translate its own configuration into a PIM configuration, map each of its actions to one PIM coroutine, and give the hosts for the union of the requests its build can yield. It should know neither the backends, nor the sessions, nor the secrets.

Himalaya is far from that after apps-only-declare (measured 2026-12-18, Himalaya fef34a93): src/pim.rs (1129 lines) and src/pim/ (1497 lines) hold the backends enum (`pim_backends!`), the conversion of each configuration block into its binding, the resolver (src/unified/capability.rs), the opened account kept across commands (`Opened`, `PimKept`), the secret keys handed to the App's secret module, the network profiles registered by hand (`NetProfile(1)` for SMTP in src/net.rs), and backend leaks in the unified commands (Maildir role paths, JMAP keywords, pimdir's queue, Graph's forced Sent copy). src/pimdir/pim.rs (741 lines) holds pimdir's binding.

The root cause is a cargo cycle: the bindings depend on io-pim to implement its traits, so io-pim cannot list the backends, and the enum was generated inside the application. Everything that needs the enum followed it there. A crate above the bindings breaks the cycle.

## Owner rulings, 2026-12-18 (design discussion)

1. Two crates. io-pim stays the contract (types and traits) the bindings implement. A new crate above the bindings, io-pim-account, holds the configuration of every account, the backends enum, the selection, the sessions and the coroutines an application runs. The bindings depend on io-pim, an application on io-pim and io-pim-account. io-pim-account defines no common API of its own (the bindings implement io-pim's), which is how it differs from the io-email aggregators; it lifts the "no shared aggregator crate" rule of the CLI shared-client pattern, as D4 (2026-12-15) did for the catalogue.
2. The unit an application sees is the account: the account name is a coroutine parameter (the default account resolved inside), `--backend` too, and the backend is chosen inside from the configuration.
3. A business coroutine yields the union of its backends' requests: an application compiled with imap and maildir gives net and fs hosts, nothing else.
4. Secrets are I/O requests like any other. A secret may be needed in the middle of a business coroutine (an HTTP 401, later an XOAUTH2 or OAUTHBEARER refusal), so the design never assumes it happens at open only. This supersedes secrets-asked-of-the-host's binding-level `PimSecretGet` (2026-12-17): a binding gets clear credentials.
5. Sessions live in the host, in a session module io-pim-account provides and the application places in `app!`; an application may write its own (neverest). The configuration tunes the module: a configuration generates a behaviour.
6. The crate is named io-pim-account (not io-pim-backend, io-pim-config, io-pim-session): an application sees accounts, not backends.
7. io-pim-account is no_std with alloc.
8. Error order is not part of parity: a consumer handles any error, whichever comes first. Himalaya validates its own input (mailbox name, page token, message parse, search query) before running a coroutine, where v3 opened the session first; parity cases depending on that order are updated, not reproduced.
9. The raw protocol commands stay in Himalaya, with its configuration and sessions: moving them into the libraries would lose what Himalaya is. The configuration and session system of io-pim-account is what the other CLIs and the apps reuse.

Kept from apps-only-declare (2026-12-17): configuration and output converted by hand in the application, no serde in io-pim nor in the bindings' configurations; the sent copy stays the application's decision; the output stays v3's and v3 parity stays the gate. Superseded: `pim_backends!` and the kept session leave the application, the `PimSession` trait and `PimKept` go.

## Review of 2026-12-18, what changed in this plan

Five read-only reviews (io-free feasibility, binding parity, sessions and secrets, order and rulings, adversarial simplicity) changed the plan as follows; each point carries its evidence in the review reports.

- The session module is plain storage. `AccountSessionTake` answers `Option`, and on `None` the business coroutine opens the session itself. A module answering through a nested coroutine (a front) can borrow nothing of the module nor of the caller (`Serve::front`, io-free/src/app.rs:105-112; `Params: 'static`, vocab.rs:18), so it would need its own copy of the configuration and could not record what it opened. The host still holds the sessions; the code opening them is io-pim-account's, not the application's.
- Selection ports Himalaya's `Resolution` as it is: one storage for every verb exchanging ids (the first configured in the storage order, whether it serves the verb or not, so ids stay valid across verbs), the sender being the storage when it declares `submit` and SMTP otherwise, vacation the first configured backend serving it. "First backend serving each capability" would mix ids and send through pimdir's queue instead of SMTP.
- No retry and drop on any failure in Himalaya's preset, as v3 (the policy is configured per application, see the fit with the apps): v3 drops the session after any failed command and reopens on the next one; retrying would double secret command runs that parity-http counts. Lost is a predicate of the session read at put time, not an error code replacing the real one.
- SMTP is never kept: io-smtp quits and closes after every send, and a kept SMTP session would time out server side before a REPL's second send.
- Secrets reuse pimalaya-config's `Secret` and memo rules instead of a new `PimSecret`; keyring and in-process OAuth refresh leave this change (no keyring crate exists, Ortie owns refresh and its storage rules). OAuth stays `ortie token show` as a command, re-run after a forget.
- `NetProfile` removal leaves this change for its own change in io-net. Meanwhile io-pim-account assigns one profile per endpoint and gives the application the per-profile settings to register, replacing Himalaya's hand-assigned profiles.
- io-pim-account-std leaves this change: a concurrent session module needs an io-free runner driving several pumps on one catalogue, which does not exist (`Run::run(&mut self)`, io-free/src/run.rs:29).
- The migration goes capability by capability across every binding (the order proven on 2026-12-16), not binding by binding, so no binding carries two trait shapes; no old surface is kept beside.
- pimdir enters the enum as a backend served by the host, not through a binding in io-pimdir: io-pimdir is a published 1.0 crate doing SQLite and fs behind `client`, which cannot depend on a git-only io-pim nor become I/O-free in this change.
- Backend leaks in Himalaya's unified commands move into outputs and declarations.
- The open apps-only-declare and secrets-asked-of-the-host land first as superseded in part, so this delta applies to a folded spec.

## Fit with the apps, 2026-12-18

A read-only pass over Pimalaya Android, Pimalaya Linux and neverest (owner ruling 9: the configuration and session system is what the other CLIs and the apps reuse).

- None of the three would run the business coroutines: their world is pimdir sync (enumerate, heads, fetch, push through io-pimdir's `PimdirRemote`) over mail, contacts, calendars and tasks, while io-pim's capabilities are online mail operations. They reuse the configuration, secrets, sessions and network profiles, maybe the send composition. Hence every layer usable alone, and sync verbs out of scope.
- neverest: an account holds named sources, two of one kind are legal (an IMAP to IMAP migration), one `msgraph` table yields three sources, SMTP belongs to a source. Hence named endpoints and the key `(account, endpoint, lane)`, selection optional with explicit addressing, a configured failure policy (neverest isolates failures per endpoint), and public openers and closers for its pools of four connections per source on threads.
- Linux: one App per worker thread, never shared, which a serial module per App fits; secrets in libsecret or GOA, never in a configuration field, hence a `Host` source and gets naming account, endpoint and use, and a memo storage shared across Apps; `NetProfile(1)` already taken for DNS and accounts added while running, hence profiles from an application base, stable; deadlines required per request.
- Android: sessions kept across native calls as handles Java holds, several per account on Java threads, and an App built per call, hence caller-held sessions; secrets sealed by Java under a keystore key, and on a 401 Java renews the token and replays once under a lock per credential (rotating refresh tokens), hence the failure policy configured per application rather than v3's for everyone.

## What

### io-pim (the contract)

- One params struct and one output struct per capability (`PimEnvelopeListParams`, `PimEnvelopes`), replacing positional arguments.
- Each capability trait implemented on the binding's configuration type, with `type Session`, its method taking `(&self, io, &mut Self::Session, &params)`. A binding keeps no state between calls.
- The session type of a binding tells whether it was lost (`is_lost`) and lists its handles (`handles`), so a module can close a session a dropped coroutine never gave back.
- One error type, `PimError`, unchanged codes: an authentication refusal stays `Secret`, a session failure `Session`.
- Kept: capability names, support levels, search options, each binding's declared rows, mail rules.
- Gone: `PimSession`, `PimKept`, `pim_backends!`, `PimRun` (every signature changes; an application runs `app.run(|io| ...)`), `PimSecretGet`, `PimSecretForget`, `PimSecretKey` in `PimSasl` (a binding gets clear credentials), `pim_message_send` (moves up).

### The bindings

io-imap, io-smtp, io-jmap, io-gmail, io-msgraph, io-maildir, io-mbox, each behind its `pim` feature:

- `XPimBackend { config, session, sent }` split into a configuration type implementing the traits and a session type.
- A session opener taking clear credentials and a closer (IMAP `LOGOUT` then close, SMTP `QUIT` then close, HTTP the layer's connections).
- Gmail and Graph: `sent` becomes the submit's output (`PimSubmitOutput`, opaque), passed to the filing; Gmail labels the id the submission gave, no longer comparing the bytes (owner, 2026-12-18).
- Outputs carry what Himalaya reads off the backend today: the mailbox path of a role alias (Maildir), the keyword spelling (JMAP), `queued` (pimdir).
- Declarations computed from the configuration where they depend on it (Maildir keywords); Graph declares its Sent copy as always filed.
- io-maildir and io-mbox: their `pim` feature stops pulling std and a host (io-fs-std, libc in src/lock/host.rs), or the no_std gate covers the network bindings only.

### io-pim-account (new repository, no_std, own cairn)

Each layer is usable alone: configuration, selection, secrets, sessions and network profiles serve an application running no business coroutine (the sync apps), and the business coroutines are built on them.

- Configuration: the accounts, a default, and for each account named endpoints, each of one backend kind behind its feature (the binding's own configuration type), with its secret sources and its network settings. Himalaya's one block per kind is the case where an endpoint is named after its kind; neverest's two IMAP sources of one account are two endpoints.
- Selection, optional: `Resolution` as Himalaya has it (storage, sender, account features, `--backend` filter, the storage order with pimdir between mbox and JMAP), with structured refusals (capability, backend, detail, filter) so Himalaya renders v3's texts. An application may address an endpoint by name instead, bypassing it.
- `PimBackendKind`, the session enum (one variant per compiled backend), and the session key `(account, endpoint, lane)`: the lane keeps a raw protocol command's session apart from the unified one, so a raw `SELECT` stays the raw command's, as v3 does.
- Session openers and closers per backend, public: an application keeping its sessions itself (neverest's pools on threads, Android's handles held by Java) opens, runs capabilities on and closes them without any module.
- Session requests, each with the account prefix: take (answers `Option`), put (the module keeps the session or answers it back to be closed), drop (answers the session back to be closed), idle (the keys of idle sessions, for a keep-alive).
- A serial session module, one per App: a map from key to its idle sessions (several per key, a pool) plus the leases taken; a take finding every lease of a key held where a serial App runs one coroutine means a holder was dropped, so the module answers that session's handles to close first. Configured by kind: keep or not, SMTP never kept. A multi-threaded application runs one App per worker, each with its module (Linux's model).
- Failure policy, configured: whether a failure other than a lost session drops the session, and whether it flushes the memo of the endpoint or of the whole account. Himalaya's preset is v3's (drop on any failure, flush the account); neverest isolates failures per endpoint.
- Secret requests, same shape: get (answers the memoised value or `None`), put, forget, each naming the account, the endpoint and the use (password, token, proxy). On `None` the coroutine resolves the source itself (process request for a command). A source `Host` says the application answers it (libsecret, GOA, Android's keystore): its module answers every get. Forget drops the memo only, never a stored secret. The memo's storage may be shared across Apps (an `Arc` from the configuration, Linux's workers). Resolution order kept: server parsed, proxy secret, network settings, then SASL or token at open.
- One coroutine per capability (select, take or open, run on the lent session, put or drop); the steps stay internal.
- Business coroutines return the backend kind with the output, which Himalaya prints.
- The send composition: Himalaya's `deliver` rule (SMTP only when the storage does not submit, its "no send-capable backend" text, Graph's forced copy, pimdir's queue), one take when storage and sender share the key.
- Keep-alive: a coroutine taking only idle sessions, running the binding's keep (IMAP `NOOP`) and putting them back, for himalaya-tui.
- Declarations of the compiled backends (`DECLARED`, `LEFT_OUT`) for `--help` footers and MCP filtering.
- Network profiles: one per endpoint, numbered from a base the application gives (Linux holds `NetProfile(1)` for DNS) and stable when accounts are added or removed while running; the per-profile settings carry TLS, proxy and the connect, read and write deadlines.
- pimdir, optional (compiled with its kind only): a backend kind served by the host (a request carrying the capability and its params, answered with the output), so selection and the enum know it; Himalaya's src/pimdir/pim.rs becomes the module answering it. Linux and Android read their store directly.
- Pure decisions (selection, keep, drop, lease) unit tested; integration tests on real things (two-level tests), carrying io-pim's open integration gaps (Stalwart send with copy).

### Himalaya

- TOML translated into io-pim-account's configuration by hand (src/config/).
- Each unified subcommand validates its own input, runs its io-pim-account coroutine and converts the output next to its command (src/unified/<domain>/).
- App policy kept: role aliases, date format, columns, the Sent copy decision.
- `app!` with the hosts: net, fs, process, search, the session and secret modules, the pimdir module.
- Raw protocol commands take their session under the raw lane; sieve keeps its own client; `account check` bypasses the module (no idle reuse).
- Deleted: src/pim.rs, src/pim/ (but its output conversions, which move next to their commands), the resolver of src/unified/capability.rs, the profiles of src/net.rs, the secret module of src/app.rs.

## Order

0. Land apps-only-declare and secrets-asked-of-the-host as superseded in part: fold what survives (capabilities, declarations, no_std) into the spec, retire catalogue.md and pool.md, skip apps-only-declare's full Stalwart gate. Close Himalaya's rebuild-from-a-flat-yardstick fold.
1. io-pim-account repository (created by the owner) with its cairn.
2. First slice, end to end: envelope list (IMAP, Maildir) and message send (SMTP submit with the IMAP copy), Raw and Command secrets, two REPL commands on one session. Proves the key, the selection, the composition, and the yields union (`PimAccountIo` bounds per backend through io-free's `capability!`, one backend gated off).
3. The rest capability by capability across every binding, path patches until the end.
4. Himalaya on io-pim-account; v3 parity (local, HTTP, Stalwart) as the gate.
5. Push, git pins and relock in one go, with the owner's grant. io-pim-account stays on git pins, in lockstep with the bindings; no crates.io release before theirs.

Out of this change, each its own change: `NetProfile` replaced by settings (io-net, then 28 consumers plus android and io-socks, after their unpushed work lands), io-pim-account-std after an io-free runner, pimdir's SQL as I/O (io-pimdir's a-host-supplies-only-io), keyring and in-process OAuth refresh.

## Owner answers, 2026-12-18

- Renew and replay on a refused secret: not in this change; Android adjusts when it comes to io-pim-account.
- Other domains (CardDAV, CalDAV, Google People, Calendar, Tasks): added when their time comes; this change is mail and Himalaya.
- Sync verbs served by the bindings: decided when neverest moves.
- In-process OAuth refresh: like the first answer, when an application needs it.
- Step 0 folds apps-only-declare and secrets-asked-of-the-host whole, not only what survives, so the spec describes the code of io-pim master and this delta removes its requirements by name.
- First slice, the trait shape: io-pim moves every capability trait to the new receiver at once (implemented on the configuration, `type Session`, the session lent, clear credentials), params and output structs coming only with the slice's capabilities, the others keeping their arguments until their turn. io-imap, io-smtp and io-maildir move every impl in the slice; io-jmap, io-gmail, io-msgraph and io-mbox move their receiver at the start of step 3, then params and outputs go capability by capability.
- First slice, the two REPL commands: proven by an integration test of io-pim-account (an App holding the session module runs two coroutines in a row on a local Stalwart and a scratch Maildir, one IMAP session opened), not in Himalaya before step 4.
- A fifth session request, `lend`, tells the host the handles of a session a coroutine opened, so a coroutine dropped after opening one leaks no stream (owner, 2026-12-18).

Consequence: the shapes the other applications need stay (named endpoints, the key with its endpoint, every layer usable alone, public openers and closers, several sessions per key), since they are cheap now and costly to change later; the options only they would set (a failure policy other than Himalaya's, the `Host` secret source, a profile base other than zero) wait for their first user.

## Open

- Android's host refuses `NetConnect` to a TLS endpoint (it opens streams by URL, rust/src/client/net.rs:433) and routes HTTP through its own throttle and trust guard: Android-side work before it uses any binding.
- Configuration reload (a TUI): the module starts over; no need today.
