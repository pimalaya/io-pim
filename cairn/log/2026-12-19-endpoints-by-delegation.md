---
cairn: log
change: endpoints-by-delegation
landed: 2026-12-19
---

# Endpoints by delegation

io-pim holds what an application used to write around the bindings. Each capability trait comes in a `Send` variant, which the bindings implement, and a local one (`PimEnvelopeListLocal`), generated with the default `Unsupported` bodies by the crate-internal `pim_capability!`. `PimEndpoint` keeps a binding's configuration, its pimalaya-config `Secret`, the session and the resolved password: it opens on the first call, closes after a failure, a lost session or a binding keeping none (`PimBackend::KEEP`, false for SMTP), forgets a refused password and closes a session a dropped call left in use. `PimBackends` orders endpoints under a user-chosen `BackendId` and routes each capability to the overridden backend or the first serving it (`PimSupports`, `PimCapabilities::support` read off the configuration). `pim_backend!` declares an enum of endpoints and delegates every endpoint trait to it, a compiled-out variant aliased to `PimNone`. `PimRun` and `PimRunAsync` run each capability, `open`, `send` (copy filed on the sender when it serves `MessageFile`, else where routed), `close` and `keep`. `PimClient` pairs an app with its backends; `PimPool` (feature `std`) lends clients to threads or tasks. `PimCapability::MessageFile` is new, served as `MessageAdd` when left out.

Commits: 73b04cd, 4ec4afd, 1b9db54, 8be4aaa, 82b3169. Downstream: the seven bindings on io-pim's Send traits (io-imap, io-smtp, io-jmap, io-gmail, io-msgraph, io-maildir, io-mbox, with `KEEP` on SMTP, `MessageFile` on Graph, Maildir keyword flags read off its configuration), the new crate io-pim-backends (`Backend`, `BackendKind`), Himalaya 2695bc42. All local, path patches, not pushed.

Gate: io-pim 48 tests and clippy with and without `std`; io-pim-backends' three Stalwart tests (one session for a send and a list with the command secret run once, a pool on four threads, a pool on tokio tasks) and its feature matrix; each binding's tests and clippy; Himalaya's tests, 18 clippy sets and the v3 parity (local 1450 of 1456, HTTP 329 of 332, Stalwart IMAP 688 of 697 and JMAP 574 of 575, every difference explained in Himalaya's log of the same day).

Capabilities moved: capability ("Capability traits in a Send and a local variant" and "Backends keyed and ordered, capabilities routed" added; "A backend declares what it serves", "An application's backends as one enum" and "Capabilities run on an App" rewritten), session ("A session opened, kept alive and lost" removed; "An endpoint holds a backend's session and secret" and "Clients run in series or in parallel" added), secret (the three secret-request requirements removed; "The secret of the configuration" added), mail ("Needs checked before any I/O", "A copy filed once" and "The message lent" rewritten for `send`).
