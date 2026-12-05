---
cairn: change
id: capability-catalogue
status: active
created: 2026-12-05
---

# A catalogue of capabilities

## Why

send-through-bound-layers and bound-layers-end-to-end proved a domain coroutine answered by a backend over io-free, end to end and live, but io-pim carries the binding machinery for it: layers as function pointers returning boxed futures (one allocation per request), backends picked by a `kind` string, a registry struct with one `Option` per request and per domain, a domain vocabulary and a second pump inside the application's, and, per protocol, configuration and session requests the application answers by hand (about 45 lines for SMTP, three vocabulary entries and three host arms). `PimSecret` is a second copy of pimalaya-config's `Secret`, and Himalaya bypasses it by resolving in the host, which takes the resolution out of I/O-free.

The owner's direction (2026-12-05): io-pim is small and holds a catalogue of capabilities, as LSP does; a library states which capabilities it implements and with which functions; an application states what it needs, declares its backends and its secret sources, and writes its configuration converters; everything else binds. Secrets are resolved inside I/O-free, the host answering only I/O leaves. One mechanism serves one session (Himalaya) and many (neverest).

This change validates the concept on sending a message through SMTP, in io-pim, io-smtp and Himalaya. It is a trial: it is not merged into any master before a second consumer (neverest or Android) is named with its verbs.

## What

### Catalogue

- `io_pim::capability`: `PimCapability` (`&'static str`) and one `pub const` per capability, only names pimdir STORAGE.md Annex B already defines: `MAIL_SUBMIT`, `MAIL_SUBMIT_COPY`, `MAIL_MESSAGE_ADD`. A capability Annex B does not name (a read) is added to Annex B first, never invented in io-pim (Annex B: "a name is never given another meaning").
- One trait `Pim: Send`, every domain in it, PIM verbs only: no protocol, no session, no `Io` in its signatures.
  - `fn capabilities(&self) -> &[PimCapability]`, borrowed from `self`, so that a backend whose capabilities are known at run time (pimdir) can state them; default empty.
  - One method per capability, named after it (`mail_submit`, `mail_message_add`), `&mut self` and its params by reference, returning `impl Future<Output = Result<Reply, PimError>> + Send`, defaulting to `Err(PimError::Unsupported)`. `Unsupported` means nothing the request asked was done (a JMAP backend may have fetched its session to learn it).
  - `close(&mut self)`, releasing what the backend holds (SMTP `QUIT`), default nothing.
- Params and replies are `#[non_exhaustive]` structs with public fields and a `new` taking the required ones. A field added later with a default breaks no caller; a new required field is a breaking change. Replies: `PimMailSubmitted { copy: Option<String> }` (the id of the copy the backend filed, if it can say), `PimMailMessageAdded { id: Option<String> }`; `PimMailMessageAdd` carries its `flags`.
- Adding a capability is `trait-new-default-item` in Cargo's SemVer reference: minor, possibly breaking only through a name clash, which io-pim's generated code avoids by calling every method by its full path (`$crate::Pim::mail_submit(..)`). io-pim being 0.1, a minor change is a 0.1.z release; a 0.2 splits every backend crate, so they are released together.
- `Pim` is not dyn-compatible (`impl Future` returns): dispatch is by generated enums, never `dyn Pim`.

### What a library writes

- `pim_impl!` maps each method it serves to an async function of its own and generates from those same lines the methods and `capabilities()`, so the statement cannot drift from the code: `pim_impl! { impl[S, V] for SmtpPimBackend<S, V> where [S: PimSecret<V>, V: SmtpPimVocab] { mail_submit => smtp_pim_submit } }`.
- The macros are `macro_rules!` only, built as the review's prototype showed: one private list of capabilities feeding callbacks, one module per method carrying its params, reply and name, `match *self` with `ref mut` so that an enum whose variants are all compiled out still builds.
- A backend is a value holding its configuration, its unresolved secret, its private session and the zero-sized `Io<V>` token of the application's vocabulary. Sendmail would hold no session; SMTP keeps one, checks it with `RSET` before reuse, and closes the handle of a session that failed to open (io-smtp fix, test failing first).
- A hand-written `impl Pim` stays possible and states its capabilities itself. One whose futures are not io-free's (tokio) cannot run in an io-free pump: the driver panics on a foreign future pending (io-free src/driver.rs). The spec says so; a host-answered backend for such cases waits for a consumer (Android).

### What an application writes

- `pim_backend!(AppBackend { #[cfg(feature = "smtp")] Smtp(io_smtp::pim::SmtpPimBackend<AppSecret, App>), .. })` and `pim_secret!(AppSecret { .. })`.
- A fallible conversion (`TryFrom`) from each configuration block to its backend, run lazily: only the backend a command retains is converted, so a malformed `smtp` block still fails only the commands that send (Himalaya's committed behaviour).
- Its choice of backend per role. io-pim has no router and no fallback: Himalaya's rules (the storage sends when it can, else SMTP; `--backend` filters; a JMAP send without submission fails `capability-missing`, never falls back) belong to the application.
- Its mapping from `PimError` to its own codes (downcast of the backend's error), and its host loop answering I/O leaves.

### Needs

- A domain coroutine states its needs from its params: `pim_mail_send_check(sender, store, &params)` is pure, runs before any I/O, and returns a structured `PimMissing { capability, role }`, which the application formats in its own words (`capability-missing`). Sending needs `mail.submit` of the sender; a copy asked needs `mail.submit.copy` of the sender or `mail.message.add` of the store (Annex B).
- Capability levels (`partial`, `server`), details and per-collection support stay in each application (owner ruling, 2026-12-01). Himalaya ties its own table to `capabilities()` by a test, so the two cannot drift; its help keeps reading its own table.

### Domain coroutine

- `pim_mail_send(sender: &mut impl Pim, store: &mut impl Pim, params: &PimMailSend)`: submits, naming the copy only to a sender stating `mail.submit.copy`; else, once sent, adds the copy to the store with the flags given; a copy failing after a successful send is a success reporting it, never a send again. It runs inside the application's one pump: the `PimMail` vocabulary, `PimMailSendIo` and `pim_mail_bound` go.
- The spec forbids `join!` in a domain coroutine (one request in flight).

### Secrets

- Trait `PimSecret<V>: Send + Sync` with `secret_get(&self, io: Io<V>)`, so a secret cannot run over another vocabulary than its backend's; `pim_secret!` writes the application's enum.
- Sources in io-pim for now (owner, 2026-12-05): `PimSecretRaw`, `PimSecretCommand` (argv, first line of the output decoded lossily and trimmed as pimalaya-config does, an error naming the command and its standard error, never its output). The application builds the argv of a shell line with pimalaya-config's own shell rule. No keyring source until a consumer needs one (desktop keyrings are commands today; Android's sealed accounts and OAuth renewal fit neither shape).
- `PimSecretMemo` (feature `std`): values keyed by source, shared by every secret of an account, `forget` on an authentication refusal so a changed password is read again. A command runs once per run however many backends name it (Himalaya cairn/spec/config.md, "spawned once per command run"). While Himalaya's other backends still resolve through pimalaya-config's `SecretResolver`, the two memos are bridged: pimalaya-config gains `get` and `insert` on `SecretResolver` (minor release), Himalaya copies across before and after a run, and `a_send_reuses_the_credential_the_storage_resolved` passes unchanged.
- A secret command gets the terminal's standard input when there is one, else none, as pimalaya-config does: the host's rule for a `ProcessExec` asked with empty input, stated in Himalaya's host.

### Sessions, one or many

- The unit of concurrency is a hosted instance: a backend with its own `NetHost` and `ReadBuffers`, since handles are numbered per host and buffers keyed by handle. The factory builds it from the configuration, TLS and proxy included, so two network backends no longer share one host's TLS or proxy.
- `PimPool<T>` (factory in the impl bounds): a maximum, idle instances; `take(n)` gives one instance until one was put back warm, then up to n; `put(instance, warm)` keeps it up to the maximum and gives back the excess for the host to close on its own host; `drain` gives every idle one for closing.
- Jobs are pulled from a queue the host owns, one job per run of an instance, so order holds and a slow job stalls nobody (neverest's driver, Android's mail workers). No static split.
- The host runs the instances one after another (Himalaya, maximum 1), on threads or as tasks. How many and which is I/O-free; running them at once is the host's colour.
- The io-free mux (change push-protocols) could later run instances in one loop; it would need a hand-written forward of the application's vocabulary (groups have no generated `forward`), and multi-handle waits in `NetHost`. Not claimed here.
- The spec requires a host to forget a handle's buffer on `NetClose`.

### Removed

`binding` (`PimLayer`, `PimFuture`, `PimBackend`, `PimBound`, `pim_bound_ask`, `PimBindError`), `mail::bound`, the `PimMail` vocabulary and `PimMailSendIo`, the `PimSecret` enum and `pim_secret_resolve`, the configuration and session requests of the test backends.

## Order

0. Baselines (needs the owner's git grant): io-pim's current state committed as it is (two changes, staged, unstaged and untracked files), Himalaya's trial put on a branch, a `pim` branch in io-smtp from flat-io. Snapshot binaries and line counts of committed Himalaya v3 and of the trial.
1. Spike on the real crates: `SmtpPimBackend` over io-free and io-smtp flat-io, `pim_mail_send` over it, every future `Send` on stable (flat-io notes rust-lang/rust#110338).
2. io-pim: catalogue, trait, macros, `pim_mail_send` and its check, secrets and memo, tests with fakes.
3. io-smtp `pim` feature: the backend, the failed-open fix, end-to-end tests there (a test of io-pim depending on io-smtp would link two io-pim).
4. Himalaya: its SMTP send through the new shape, every rule at risk tested.
5. Pool: hosted instances, a test in io-smtp with three hosts on three threads pulling one queue, a failing first authentication stopping the batch.
6. Live, on the owner's word: `message send` through the Fastmail test account.
7. Report, fold, log.

## Stop criteria

- The spike fails `Send` on stable: stop.
- Any Himalaya test changes, or any exit code, error code or message differs from v3: stop.
- Himalaya's glue for SMTP send above 350 lines (693 in the trial, src/pim.rs and src/smtp/pim.rs), or above 25 lines per protocol beyond the configuration conversion (which every design writes): stop, no gain.
- io-pim production code above 900 lines, or `macro_rules!` bodies above 30 % of it: stop, the plumbing has moved.
- A public io-pim item read only by tests is cut, except the two accepted here as the concept's proof: the copy path of `pim_mail_send` (no storage backend on io-pim yet) and the pool beyond one instance.
- Lines added across the family above three times the lines Himalaya deletes: no merge before a second consumer.

## Not in this change

Other capabilities and domains (reads, contacts, calendars), the JMAP, IMAP and Maildir backends, a router with fallback, a keyring source, an `Unconfirmed` error class (neverest's submit), a host-answered backend, neverest, Android, the io-free mux, moving the secret sources out of io-pim, sendmail's crate, io-pim's README, CHANGELOG and CI.
