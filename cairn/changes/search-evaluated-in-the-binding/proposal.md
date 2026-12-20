---
cairn: change
id: search-evaluated-in-the-binding
status: landed
created: 2026-12-19
---

# Search evaluated in the binding

## Why

Maildir and mbox have no server to search: they read each message and ask the host whether it is a hit, through the `PimSearchMatch` request. Himalaya answers it with a `search` module in its catalogue, holding the query it set on the App before the run, and evaluates it with io-pimdir's mail matcher (`SearchEmailsQuery::matches`, which reads `PimdirMail` and calls `match_mails`).

The owner found the module out of place (2026-12-19): every other module of the catalogue does I/O (net, fs, process, random, time), this one is a pure computation dressed as a request, it carries application state set before the run, and every other application searching a Maildir must write its own host.

The search already reaches the binding as a filter: `PimEnvelopeSearchParams::search` carries the `PimSearchFilter` Himalaya lowers its query to for IMAP, JMAP, Gmail and Graph. Maildir and mbox can evaluate that filter themselves, inside their coroutine, yielding only their filesystem requests.

## What changes

- io-pim gains `pim_search_hit(filter, raw, flags) -> bool`, behind a feature `hit`, which walks a `PimSearchFilter` over a raw message and its flags. It reads the message with io-pimdir's `PimdirMail` (feature `mail`, `no_std`), so a hit means what it meant in v3, where Maildir and mbox ran pimdir's matcher.
- io-pimdir exposes on `PimdirMail` the three primitives the walk needs, today `pub(crate)`: whether a text column holds a text (`fold::holds` over `extract.column`), whether an address field seeks an address (`seeks`), and the message's date key, summary and flags. Additive, no format or behaviour change.
- io-pim drops `PimSearchMatch` and `PimSearchMatchParams`.
- io-maildir and io-mbox drop the `Yields<PimSearchMatch>` bound and their `Hits` keep, and call `pim_search_hit` in the coroutine; they enable `io-pim/hit`.
- Himalaya drops the `search` module of src/app.rs, the query it sets on the App, and `SearchEmailsQuery::matches`; Maildir and mbox searches run on the filter alone.

## Open points

1. Where the walk lives. Ruled by the owner (2026-12-19): in io-pimdir behind a feature `pim`, the model of the other io-* crates; adding an optional dependency breaks nothing. It ships with phase A of io-pimdir's the-store-on-io-free, as `io_pimdir::pim::pim_search_hit`, and io-maildir and io-mbox depend on `io-pimdir/pim`.
2. Lossy lowering. `lower` maps the text fields `attachment:` and `place:` to `Text` (anywhere), and resolves dates to days and instants in the zone where pimdir compares its date key to bounds. v3 evaluated the query itself, so a case like `attachment:report` may hit more messages than in v3. Proposed: let the local parity decide; a case that differs gets its own filter variant (e.g. `AttachmentText`), which IMAP, JMAP, Gmail and Graph then refuse or translate.
3. Terms pimdir answers but the filter cannot hold (`encrypted:`, `has:body`, `kind:`) are refused today by `search_option` before lowering, on every backend. Unchanged.

## Gates

- io-pim: unit tests of `pim_search_hit`, one per filter variant, on raw messages built in the test; clippy with and without `hit`.
- io-maildir, io-mbox: their search tests; clippy `--all-features`.
- Himalaya: tests, the 18 clippy sets, the local parity (1450 of 1456 today, the six malformed encoded-word cases) with its Maildir and mbox search cases unchanged.

## Superseded details

The signature and the plan of the work are io-pimdir's cairn, changes/the-store-on-io-free/night.md (2026-12-19): `pim_search_hit(filter, &PimdirMail)`, the pimdir backend evaluating with it too, the night order and the gates.
