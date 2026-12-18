---
cairn: change
id: apps-only-declare
status: landed
created: 2026-12-17
---

# Apps only declare

## Why

io-free gives the I/O-free bricks, io-pim the PIM business bricks, and each io-* binding its protocol with an implementation of the contract. Everything is bound already, yet Himalaya still holds a hand-written multi-backend account client on top of the bindings: v3's src/unified/client.rs (1237 lines) shrank into Himalaya's src/pim.rs instead of leaving the app. Measured on 2026-12-17 (Himalaya 1ebf1265):

- src/unified/capability.rs, about 1290 lines out of tests: the table of what each backend serves (IMAP, JMAP, Gmail, Graph, Maildir, mbox, pimdir), its refusals and notes. Facts about the bindings, unchanged since v3.
- src/pim.rs `Storage` and `dispatch!`, 200 lines: an enum over the seven backends, one `match` per contract method.
- src/pim.rs `Opened`, `kept`, `is_lost`, `keep_alive`, `connect`, about 140 lines: the session kept between REPL and MCP commands, dropped once lost, IMAP `NOOP`.
- src/pim.rs `route`, `deliver`, `send`, about 155 lines: an account as a storage plus a sender, the copy filed after a send, pimdir's queue.
- src/pim.rs `open`, `stored`, `logins`, about 145 lines, and `app.run(|io| storage.x(io))` everywhere for want of a run extension.
- 201 lines of imports, most behind a `cfg`, one file serving seven features.

Every app reaching several backends (Himalaya, the Android app, the Linux client) would write the same layer again.

io-pim had part of it: `d46e376` gave every backend a `capabilities()` (`pim_impl!`) and a `PimPool`; `d3e4ba1` (replace the catalogue with the pim contract) deleted both, and cairn/spec/catalogue.md and cairn/spec/pool.md still describe them.

## Owner rulings, 2026-12-17

- Himalaya is only an `app!` (the hosts), a `pim_backends!` (the backends), its configuration with `impl From` into the bindings' PIM configurations, and the matching of its input (arguments) and output.
- The conversion of configuration and output stays in the app, by hand: no serde in io-pim nor in the bindings' PIM configurations (the app picks its shape).
- The output stays v3's: Himalaya's parity with v3 stays the gate.

## What

1. Capabilities declared by the bindings: each binding states, as data, which capabilities it serves and how (served, partly, left to the server once connected), with the notes a refusal or `--help` prints. io-pim names the capabilities and the support levels.
2. `pim_backends!` in io-pim: an app lists its backends, one line each under its own `cfg`, and gets the enum, every contract trait implemented by delegation, and the union of their capability tables.
3. A session kept across commands: a trait the bindings with a session implement (lost, kept alive), and the kept strategy in io-pim, an app picking it.
4. An account: a storage and a sender, the copy of a sent message filed in the storage, composed above the contract.
5. `PimRun`: the contract's methods run on an App, as io-imap's `ImapRun` does.
6. Himalaya moved onto it: src/pim.rs and src/unified/capability.rs reduced to the conversions and the commands.

## Owner answers, 2026-12-17

- Q1, the account: the sent copy stays the app's decision (Himalaya design: the config owns the Sent copy, ruling A unchanged). io-pim gives the composition as a helper (submit through the sender, then add the copy to the storage), not a capability.
- Q2, the capabilities: io-pim holds the complete list (every capability, the support levels, the search options); each binding declares, as `const` data, its sub-list with its level and note per capability, present only when it is compiled. A build shows the backends it compiles; a compiled-out backend is named with its missing feature. This lifts the 2026-12-15 ruling that every build shows every backend's rows; the full build, the one parity runs, stays v3's.
- Q3, the session: the kept session each binding holds today, plus a small trait (lost, kept alive) and a kept strategy in io-pim. `PimPool` stays out until a pool serves.
- Q4: cairn/spec/catalogue.md and cairn/spec/pool.md are replaced by this change's delta.
