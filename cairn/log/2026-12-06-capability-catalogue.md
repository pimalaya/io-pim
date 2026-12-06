---
cairn: log
change: capability-catalogue
landed: 2026-12-06
status: landed
---

# A catalogue of capabilities

io-pim holds a catalogue of PIM capabilities, as LSP does: `capability` names them as pimdir STORAGE.md Annex B does (`mail.submit`, `mail.submit.copy`, `mail.message.add`); one trait `Pim` holds a method per capability, each refusing with `PimError::Unsupported` by default, naming no protocol, session or `Io`; `pim_impl!` writes a library's methods and `capabilities()` from the same lines, `pim_backend!` an application's enum of backends, `pim_secret!` its enum of secret sources. `pim_mail_send` and `pim_mail_send_check` run over any `Pim`; secrets resolve inside I/O-free through `PimSecretRaw`, `PimSecretCommand` and, under `std`, `PimSecretMemo`; `PimPool` hands out backend instances, one until one authenticated. The binding machinery of the two earlier trials (`binding`, `mail::bound`, the `PimMail` vocabulary, the old secret enum) is gone; send-through-bound-layers and bound-layers-end-to-end are `abandoned`, never folded. io-smtp serves `mail.submit` through its `pim` feature (its pim-backend change), Himalaya sends through it (its send-through-the-capability-catalogue change).

The owner accepted the landing on 2026-12-06, with the stop criteria of the report as measured: io-pim's production code past 900 lines (986, 583 without docs and blanks), left as measured by the owner's ruling of 2026-12-05 (point 2), which also keeps `pim_mail_send_check` though production does not read it yet; Himalaya's glue under 350 lines once the network answers and the program runner moved to pimalaya-stream (point 1). Params and outputs are plain structs, the family rule (no `#[non_exhaustive]`) winning over the proposal: a field added to a params struct is breaking, a capability added stays minor.

Folded first, backends-with-their-own-network's delta after it: its two MODIFIED requirements replace this change's "Needs checked before any I/O" and "A copy filed once", the sender and store roles gone. The spec is new; this change creates it.

Capabilities moved: catalogue (new: "A catalogue of capabilities", "A backend states what it implements"), mail (new: "Needs checked before any I/O", "A copy filed once", in backends-with-their-own-network's words), secret (new: "Secrets resolved inside I/O-free"), pool (new: "One pool for one or many", "A host forgets a closed handle").

Verified by tests/catalogue.rs, tests/send.rs, tests/secret.rs and tests/pool.rs, and, across crates, io-smtp tests/pim.rs (two sends on one session, a password command run once for two backends, three instances on three threads pulling one queue, a first authentication failing stopping the batch).

Left open, owner items unticked in tasks.md:

- Himalaya's rules at risk, each to be tested: credential once per run, JMAP without submission `capability-missing`, sender selection, `--backend` filter, Graph `--no-save`, a bad `smtp` block on a read command (the secret failure message and `recipient-refused` already pass on v3 too).
- The v3 oracle on the send and account commands, binaries side by side.
- The live `message send` through the Fastmail test account, on the owner's word.
- The memo race: two resolutions of one command running at once both run it (src/secret/memo.rs), stated as such in secret.md until the owner rules on an in-flight marker or accepts the double run.
- The pool bound: `PimPool` bounds each take, not the instances out (src/pool.rs), stated as such in pool.md until the owner rules on counting them or keeps the bound per take.
