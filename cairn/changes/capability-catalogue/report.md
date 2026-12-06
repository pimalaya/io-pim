---
cairn: change
id: capability-catalogue
part: report
---

# Report, 2026-12-05

## Outcome

The concept runs end to end, and two stop criteria tripped, so the run stopped before the live send and before any fold.

- io-pim: catalogue (`capability`), one trait `Pim` with refusing defaults, `pim_impl!`, `pim_backend!`, `pim_secret!`, `pim_mail_send` and its check, secret sources (raw, command, memo under `std`), `PimPool`. 21 tests, `no_std` and `std` builds, clippy and missing-docs clean.
- io-smtp (branch `pim`, change pim-backend): `smtp_session_connect` and `smtp_session_start` split out of `smtp_session_open` (unchanged), feature `pim` with `SmtpPimBackend`. 7 end-to-end tests over a loopback server and `NetHost`, three instances on three threads among them. The two fixes (close the handle of a failed start, forget a refused secret) were each mutated away and their test failed. The whole suite passes.
- pimalaya-config (change a-memo-shared-with-io-free): `CommandConfig::argv`, `SecretResolver::get` and `insert`. 67 tests.
- Himalaya (master working tree, uncommitted): src/pim.rs over the new shape, src/smtp/pim.rs gone (now in io-smtp). 898 tests pass, among them the trial's `a_refused_recipient_fails_message_send_coded` and a new `a_send_whose_credential_command_fails_says_so_as_the_resolver_does`; both also pass on a v3 snapshot, so those messages are identical. `a_send_reuses_the_credential_the_storage_resolved` passes: the secret resolves in I/O-free and the two memos are bridged. One test failed once in six full runs and never again; it was not identified.

## Stop criteria

| Criterion | Threshold | Measured | |
|---|---|---|---|
| Spike `Send` on stable | holds | holds (real io-free, io-smtp, io-pim) | pass |
| Himalaya tests and codes unchanged | none differ | none differ (send paths checked against v3) | pass |
| Himalaya glue for SMTP send | 350 lines | 403 at first; 296 (225 without docs and blanks) once the network answers and the program runner moved to pimalaya-stream; trial 693 | pass after the move |
| Per protocol beyond configuration | 25 lines | 1 enum line; conversion 65 | pass |
| io-pim production code | 900 lines | 986 (583 without docs and blanks); before 610 | **tripped** |
| `macro_rules!` share of io-pim | 30 % | 23 % (224 lines) | pass |
| Public items read only by tests | cut, but the copy path and the pool | `pim_mail_send_check`, `PimMailSendMissing`, `PimMailSendRole` (Himalaya checks with its own table) | to cut |
| Family lines vs Himalaya deleted | 3 times | Himalaya deletes nothing (`SmtpClient` stays for `smtp send` and `account check`) | no merge before a second consumer |

## Where the lines go

Himalaya src/pim.rs, 403 lines: imports 59, declarations 21, host and send 58 (the memo bridge 10), configuration conversion 65, error mapping 74 (the secret error rebuilt as the resolver writes it, 24), network answers 40, process runner 51, pump 16. The network answers and the process runner (91) are host code every application repeats: in pimalaya-stream (`NetHost::answer`, a process host) they would bring the file to about 310.

io-pim, 986 lines: 40 % rustdoc. The catalogue and its macros 260, the send coroutine and its check 166, secrets 277 (memo 70), pool 82, errors 65.

## Findings

- Rule conflict: the plan asked `#[non_exhaustive]` params with `new`; the family rule (no `#[non_exhaustive]`, struct literals) won, so a field added to a params struct is a breaking change, while a capability added stays minor.
- Corrected on 2026-12-05: the empty SCRAM-SHA-256 nonce Himalaya builds (src/sasl.rs:52) is no v3 defect, `SmtpClientStd::connect` draws one when it is empty; the io-smtp backend did not, a regression of this trial, fixed on io-smtp `coroutine-v2` (the backend draws it at each session, SCRAM under `std` only).
- The generated code calling methods by full path held: an application trait with a method named after a capability compiles beside the enum.
- A pool instance needs its own host (handles are numbered per host), which the test's `Hosted` carries; the first job runs alone, then up to the maximum, each thread pulling one queue.
- io-smtp and Himalaya depend on io-pim by path (`../io-pim`, no remote), and Himalaya on io-smtp and pimalaya-config by path: nothing here can be pushed as is.

## Left

Live send on the Fastmail test account (owner's word), the fold and logs in io-pim, io-smtp and pimalaya-config, CHANGELOGs, and the owner's ruling on the two tripped criteria.

## Addendum, owner ruling (point 1)

The network answers and the program runner moved to pimalaya-stream (change one-answer-per-group): `NetHost::answer` answers a request of io-free's network group, and `ProcessHost` (feature `process`) runs a program, lending the terminal to one given no input when `terminal` is set. Himalaya's src/pim.rs and io-smtp's tests/pim.rs call them; io-smtp's own std client keeps its match, its `Smtp` vocabulary not embedding the group. Himalaya: 900 tests pass, clippy clean. Himalaya and io-smtp now take pimalaya-stream by path as well.

## Addendum, owner ruling (point 2), 2026-12-05

`pim_mail_send_check` stays, though nothing in production reads it yet: declaring what a domain coroutine needs is part of the concept. The rustdoc stays as written; the 900-line criterion is left as measured (986 raw, 583 code) and revisited later if needed.
