---
cairn: tasks
change: capability-catalogue
---

## 0. Baselines (owner's git grant first)

- [x] io-pim: commit the current state as it is
- [x] Himalaya: put the send-through-io-pim trial on a branch, master back clean
- [x] io-smtp: `pim` branch from flat-io
- [x] Snapshot committed v3 and trial binaries, line counts of src/pim.rs and src/smtp/pim.rs

## 1. Spike

- [x] `SmtpPimBackend` over io-free and io-smtp flat-io, `pim_mail_send` over it, `Send` asserted on stable

## 2. io-pim

- [x] `capability`: `PimCapability`, `MAIL_SUBMIT`, `MAIL_SUBMIT_COPY`, `MAIL_MESSAGE_ADD`
- [x] Params and outputs as plain structs (family rule: no `#[non_exhaustive]`)
- [x] Trait `Pim`: `capabilities()`, defaulted methods, `close`
- [x] Private capability list, `pim_impl!`, `pim_backend!` (full paths, `match *self`, cfg on variants, all variants off)
- [x] `pim_mail_send`, `pim_mail_send_check`, `PimMissing`
- [x] `PimSecret<V>`, `pim_secret!`, `PimSecretRaw`, `PimSecretCommand`, `PimSecretValue` (redacted `Debug`), `PimSecretMemo` (`std`, `forget`)
- [x] `PimPool<T>`: first warm alone, `put` giving the excess back, `drain`
- [x] Remove `binding`, `mail::bound`, the `PimMail` vocabulary, the old secret module
- [x] Tests with fakes: the behaviours of tests/send.rs, copy by sender or store, check before I/O, a backend's capabilities, all variants off, a hand-written impl, memo once and forgotten, pool rules, every future `Send`

## 3. io-smtp `pim` feature

- [x] Cairn change in io-smtp
- [x] Close the handle of a failed open (test failing first)
- [x] `SmtpPimBackend<S, V>`, `SmtpPimConfig`, `SmtpPimVocab`, kept session, `RSET`, `QUIT` on close
- [x] End to end against a loopback server: two sends on one session, dropped session reopened, command password once

## 4. Himalaya

- [x] New cairn change, send-through-io-pim marked superseded: Himalaya cairn/changes/send-through-the-capability-catalogue, whose proposal names the trial it replaces (the trial lived on its branch send-through-io-pim, with no change folder)
- [x] pimalaya-config: `SecretResolver::get` and `insert`, argv of a shell line (cairn change there)
- [x] Enum, `TryFrom` lazily, memo bridge, stdin rule, error mapping, host loop
- [x] Test tying src/capability.rs to `capabilities()`
- [ ] Rules at risk, each tested: credential once per run, JMAP without submission `capability-missing`, sender selection (maildir + jmap + smtp sends over SMTP), `--backend` filter, Graph `--no-save`, bad `smtp` block on a read command, secret failure message, `recipient-refused`
- [x] Whole suite unchanged, clippy; the secret failure and `recipient-refused` tests also pass on a v3 snapshot
- [ ] v3 oracle on the send and account commands (binaries side by side)
- [x] Line counts against the stop criteria

## 5. Pool

- [x] Hosted instance (backend, `NetHost`, `ReadBuffers`), test in io-smtp: three hosts on three threads, one queue, first authentication failing stops the batch

## 6. Live

- [ ] On the owner's word: `message send` through the Fastmail test account

## 7. Close

- [x] Report with the stop criteria measured
- [x] Mark the two earlier changes superseded: send-through-bound-layers and bound-layers-end-to-end set `abandoned` (the standard has no superseded status), each naming this change, their deltas marked never to be folded (2026-12-06)
- [x] Fold into io-pim cairn/spec with backends-with-their-own-network's delta after this one, log (2026-12-06: catalogue.md, mail.md, secret.md, pool.md; the owner items below stay open)

## Left for the owner (coherence review of 2026-12-06)

- [ ] The memo runs a command twice under concurrency: `PimSecretMemoCommand::get` (src/secret/memo.rs) reads the memo, releases its lock, runs `ProcessExec`, then inserts, so two instances resolving the same command at once both run it, as the delta's pool scenario (three instances on three threads) may. The delta and docs now say so. Trigger: a ruling on holding a per-argv in-flight marker (or an async lock) across the command, or on accepting the double run for interactive commands.
- [ ] `PimPool` does not bound the instances out: `take` (src/pool.rs) limits each call to `max`, and `put` the idle ones, but nothing counts the instances taken and not yet put back, so two takes before a put hand out more than `max`. The delta and docs now say "per take". Trigger: a ruling on counting instances out (a `put` or a drop decrementing), or on keeping the bound per take as the contract.
