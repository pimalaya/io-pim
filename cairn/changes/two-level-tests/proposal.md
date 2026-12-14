---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Two test levels

## Why

GUIDELINES tests-002 (ruled 2026-12-14) and the owner's rulings 1 to 9 of io-free cairn/changes/family-two-level-tests: unit tests in src/ drive a coroutine by hand and touch no network; integration tests in tests/ run production code through the public interface against real implementations; no test code in production; a failure policy (reopen, retry, pool) is a pure decision a unit test covers; integration gaps are filled. io-pim is a library: ruling 5 (helpers copied per test module) and ruling 6 (application orchestrations) do not apply; Q6 (where a hand-driver test placed in tests/ belongs) does, and stays open.

Read on master at 508753c (working tree clean). io-pim has no unit test in src/ (no `#[cfg(test)]`, no `#[test]`, no sibling tests.rs) and no test code in its production files. Its 26 tests live in tests/: four binaries sharing tests/common/mod.rs (68 lines), a hand driver that resumes a `Pump` and answers each `ProcessExec` yield in process with a canned `ProcessOutput`. No helper stands in for a host or the network, and no test opens a socket: tests/ holds no fake. The 3 doctests are `ignore`d (they name types of io-smtp and the application).

## Counts

Before: src/ 0 unit tests; tests/ 26 (catalogue 4, pool 4, secret 5 with `std` only, send 13); 26 with `--all-features`, 21 with the default features (tests/secret.rs has `required-features = ["std"]` in Cargo.toml); 3 doctests ignored.

| Category | tests/catalogue.rs | tests/pool.rs | tests/secret.rs | tests/send.rs | Total |
|---|---|---|---|---|---|
| D | 0 | 0 | 0 | 0 | 0 |
| U | 2 | 0 | 0 | 2 | 4 |
| H | 2 | 0 | 5 | 11 | 18 |
| F | 0 | 0 | 0 | 0 | 0 |
| C | 0 | 0 | 0 | 0 | 0 |
| P | 0 | 4 | 0 | 0 | 4 |
| G | 0 | 0 | 0 | 0 | 0 |
| I | 0 | 0 | 0 | 0 | 0 |
| K | 0 | 0 | 0 | 0 | 0 |
| Total | 4 | 4 | 5 | 13 | 26 |

- D: none.
- U: 4, pure tests in tests/ of the crate's own items (`pim_impl!` and `pim_backend!` expansions, `pim_mail_send_check`); they move to src/ (see question 3 for the macros).
- H: 18, coroutines driven by hand through tests/common/mod.rs `run` (27 lines) or `run_pure` (6 lines over `run`); their place is Q6.
- F, C: none (no fake host, network module or socket peer exists).
- P: 4, `PimPool` is already the pure decision (no I/O, no driver); its tests move to src/pool.rs.
- G: none (no `#[global_allocator]`, no `log::set_logger`).
- I: none; see the integration gaps.
- K: none.

No earlier inventory existed for io-pim.

## Tests

The helpers named in the Today column: tests/common/mod.rs `run` (lines 21 to 47, 27 lines: a `Pump::<Test, _, _>` over the `Test` vocabulary of lines 15 to 19, each `TestYield::Exec` answered by the test's closure and recorded), `run_pure` (lines 49 to 54, 6 lines: `run` with a closure that panics, asserting no program ran), `output` (lines 56 to 63, a `ProcessOutput` builder), `assert_send` (lines 65 to 68, a compile-time `Send` check). The test backends of tests/catalogue.rs and tests/send.rs are in-process `Pim` implementations written with `pim_impl!`: they record what they are handed and return canned outputs, do no I/O and stand in for no host or network (see question 2).

### tests/catalogue.rs

| Test | Today | Cat | Target |
|---|---|---|---|
| `a_backend_states_the_capabilities_it_maps` | pure (no driver), test backends `Submitter`, `Store<T>`, `Nothing` | U | `pim_impl!` expansion of `Pim::capabilities` and the default of `Pim` and `()`, unit test in src/pim.rs (question 3) |
| `a_capability_not_mapped_is_unsupported_without_io` | hand driver `run_pure` | H | default `Pim` methods returning `PimError::Unsupported` with no yield |
| `an_enum_of_backends_goes_to_the_variant` | hand driver `run_pure`, `assert_send` | H | `pim_backend!` dispatch, `Send` futures, an application trait method of the same name (`AppOwn::mail_message_add`) staying unambiguous |
| `an_enum_with_every_backend_compiled_out_builds` | pure, compile-only (no assertion at run time) | U | `pim_backend!` with every variant under `#[cfg(any())]` building, unit test in src/pim.rs or a doctest (question 3) |

### tests/pool.rs

| Test | Today | Cat | Target |
|---|---|---|---|
| `a_cold_pool_hands_out_one_instance` | pure | P | `PimPool::take(&mut self, jobs: usize, make: impl FnMut() -> Result<T, E>) -> Result<Vec<T>, E>` while cold, unit test in src/pool.rs |
| `a_warm_pool_hands_out_idle_ones_first_up_to_its_maximum` | pure | P | `PimPool::take` once warm, idle first, capped at `max`, unit test in src/pool.rs |
| `a_full_pool_gives_back_what_it_does_not_keep` | pure | P | `PimPool::put(&mut self, instance: T, warm: bool) -> Option<T>` and `PimPool::drain(&mut self) -> Vec<T>`, unit test in src/pool.rs |
| `a_failing_factory_fails_the_take` | pure | P | `PimPool::take` propagating the factory's error, zero jobs making nothing, unit test in src/pool.rs |

### tests/secret.rs (`std` only)

Local helpers: `argv` (lines 28 to 30) and `get` (lines 32 to 36, 5 lines over `run`).

| Test | Today | Cat | Target |
|---|---|---|---|
| `a_command_gives_the_first_line_it_prints` | hand driver `run` | H | `PimSecretCommand::get`: first line, CRLF trimmed, invalid UTF-8 replaced |
| `a_failing_command_reports_its_error_never_its_output` | hand driver `run` | H | `PimSecretCommand::get` on a non-zero status: `PimSecretError::Command`, stdout never carried, empty stdin |
| `an_empty_command_runs_nothing` | hand driver `run` (no yield) | H | `PimSecretCommand::get` refusing an empty argv before any yield |
| `a_memo_runs_a_command_once_for_every_backend_naming_it` | hand driver `run` | H | `PimSecretMemoCommand::get` and `forget` over one `PimSecretMemo` |
| `an_enum_of_sources_goes_to_the_variant` | hand driver `run` | H | `pim_secret!` dispatch of `get` and `forget`, `PimSecretRaw` yielding nothing |

The first three need no `std` (`PimSecretCommand` is not gated): they run only with `std` today because the file imports `memo`.

### tests/send.rs

Local test code: `Refusal`, `Submitted`, `Added` (lines 25 to 72), backends `Sender`, `FilingSender`, `Store`, `Both`, `Witness` and the `Backend` enum (lines 74 to 221), builders `params`, `submitted`, `added`, `missing` (lines 223 to 254).

| Test | Today | Cat | Target |
|---|---|---|---|
| `a_send_without_copy_submits_only` | hand driver `run_pure`, `assert_send` | H | `pim_mail_send` without copy: `Sent`, no addition |
| `a_backend_filing_copies_gets_the_collection_and_no_one_adds` | hand driver `run_pure` | H | `pim_mail_send` through a `mail.submit.copy` backend: `Filed(copy_id)`, no addition |
| `a_copy_not_filed_by_the_submission_is_added_once_sent` | hand driver `run_pure` | H | `pim_mail_send` submit then add, collection and flags carried |
| `one_backend_may_submit_and_add_the_copy` | hand driver `run_pure` | H | `pim_mail_send` with one backend stating both capabilities |
| `the_order_of_the_backends_decides_between_two_alike` | hand driver `run_pure` | H | `pim_mail_send` preference order (private pure `submitter` and `adder` underneath) |
| `a_filing_backend_serves_a_copy_before_an_earlier_submitter` | hand driver `run_pure` | H | `pim_mail_send` preferring `mail.submit.copy` (private pure `submitter`) |
| `a_copy_failing_after_the_send_is_reported_never_sent_again` | hand driver `run_pure` | H | `pim_mail_send` returning `Unfiled(err)` after a sent message, one submission |
| `a_copy_nobody_serves_is_reported_unfiled` | hand driver `run_pure` | H | `pim_mail_send` returning `Unfiled(Unsupported)` |
| `a_failed_submission_files_no_copy` | hand driver `run_pure` | H | `pim_mail_send` failing before the addition |
| `a_send_without_a_submitting_backend_is_unsupported` | hand driver `run_pure` | H | `pim_mail_send` refusing with `Unsupported` before any call |
| `a_send_needs_a_backend_stating_submission` | pure | U | `pim_mail_send_check` naming `MAIL_SUBMIT`, unit test in src/mail/send.rs |
| `a_copy_needs_a_filing_submitter_or_an_adding_backend` | pure | U | `pim_mail_send_check` naming `MAIL_MESSAGE_ADD`, unit test in src/mail/send.rs |
| `a_send_hands_each_backend_the_bytes_of_the_caller` | hand driver `run_pure`, backend `Witness` (no enum) | H | `pim_mail_send` lending the caller's bytes to both calls (spec mail.md, "The message lent") |

## Test-only code in production files

None. src/ holds no `#[cfg(test)]` item, scripted host, fake, fixture builder or test-only constructor, variant or constant (grep of src/ on 508753c). `impl Pim for ()` (src/pim.rs line 116) is production: the backend of a role an application leaves empty. Total: 0 lines.

Moving tests into src/ needs no seam either: the crate is `#![no_std]` with `extern crate alloc`, so a test module needing std declares `extern crate std;` inside itself, never in src/lib.rs.

## Fakes in tests/

None.

| File | Lines | Stands in for | Fate |
|---|---|---|---|
| tests/common/mod.rs | 68 | nothing: hand driver (`run` 27, `run_pure` 6, `output` 8, `assert_send` 4, `Test` vocabulary 5) | H helper, place per Q6 |
| tests/catalogue.rs | 19 to 103 (85) | nothing: in-process `Pim` backends (`Submitter`, `Store<T>`, `Nothing`, `Backend`, `Empty`, `AppOwn`) as subjects of the macros | stays with its tests (questions 2 and 3) |
| tests/send.rs | 25 to 254 (230) | nothing: in-process `Pim` backends recording calls, canned outputs | stays with its tests; the backends `pim_mail_send_check` needs are copied into src/mail/send.rs when the 2 U rows move (question 4) |

## Integration gaps

Ruling 8, behaviour no test covers against a real implementation:

1. `PimSecretCommand` and `PimSecretMemoCommand` run by a real process host (io-process-std) on real programs of the OS: a program printing several lines, a program exiting non-zero with stderr, a program that cannot start (`status: None`, the reason in stderr; no test covers it at all today), stdin empty. Real thing: the OS. Fits io-pim tests/ with io-process-std as a dev-dependency (it does not depend on io-pim, no cycle).
2. `pim_mail_send` with real backends: io-smtp's `SmtpPimBackend` submitting and io-imap's `ImapPimBackend` adding the copy to Sent with `\Seen`, then a copy refused (missing mailbox) reported `Unfiled`. Container: Stalwart (SMTP and IMAP). Cannot live in io-pim without a dev-dependency cycle (io-smtp and io-imap depend on io-pim); see question 5.
3. `mail.submit.copy` served by a real backend (JMAP `EmailSubmission/set` with `onSuccessUpdateEmail`, or IMAP with a server-side copy): no backend of the family states it yet (io-jmap has no `pim_impl!`). Container: Stalwart (JMAP), or the Fastmail account. Waits on that backend.
4. Spec pool.md scenarios: "First authentication failing" (a pool of four, a wrong password, ten jobs, one authentication tried) and "Three instances on three threads" (each message leaves once on its own session) are covered by no test against a real server. Container: Stalwart, with io-smtp or io-imap and the std hosts; outside io-pim (questions 5 and 6 below).

Not integration, but uncovered: spec secret.md says two resolutions running at once may both run the command (the memo locked around reads and writes only). No test pins it; a hand-driven unit test can (resume resolution A to its `Exec` yield, run resolution B to completion, then A: two runs, memo holding one value). See question 7.

## Questions for the owner

1. Q6 for io-pim: 18 H tests drive by hand from tests/ through tests/common/mod.rs (`run` 27 lines, `run_pure` 6, over a 5-line `Test` vocabulary). Move them to src/ (helper copied per module or once per crate under a test module) or keep them in tests/. Not decided here.
2. The test backends of tests/catalogue.rs and tests/send.rs (in-process `Pim` implementations recording calls, canned outputs, no I/O) are classified as part of the hand-driven setup, not fakes: they stand in for no host, network or socket peer, and `pim_mail_send` is generic over `Pim`, so a backend is its only possible counterpart. Confirm.
3. The macro tests (`pim_impl!`, `pim_backend!`, `pim_secret!`): from tests/ they prove the expansion in a foreign crate (`$crate` paths, the `__private` re-exports, `#[cfg(any())]` variants, a same-named application method). Moved into src/ they lose that view, since `$crate` resolves to `crate` there. Proposed: the 2 U rows go to src/pim.rs and each macro gets one doctest that is not `ignore`d, built on a local unit backend, to keep the foreign-crate check; the 3 ignored doctests stay as they are. Alternative: keep both macro rows in tests/ as K.
4. The 2 U rows of `pim_mail_send_check` need backends stating capabilities, so `Sender`, `FilingSender`, `Store` and `Both` would exist both in src/mail/send.rs's test module and in tests/send.rs if Q6 keeps the H rows in tests/. Accept the duplication, or keep these 2 rows with the H rows wherever Q6 puts them.
5. Gaps 2 and 4 need io-smtp and io-imap backends together on Stalwart. Proposed home: Himalaya's binary tests (it composes both and owns the send command), or io-imap tests/pim.rs which already composes an io-pim enum; not io-pim, to avoid a dev-dependency cycle.
6. Spec pool.md "A host forgets a closed handle" is a requirement on hosts (a read buffer removed on `NetClose`), not on `PimPool`: io-pim has no code under it and cannot test it. Move it to the host's spec (io-net-std or io-free) when gap 4 is written.
7. Add the hand-driven unit test of the memo's concurrent resolutions (behaviour stated in spec secret.md, uncovered)?
8. No delta.md: this inventory moves no requirement (cairn has no cairn.toml, `require_delta` defaults to false), although AGENTS.md lists a delta for every change. A delta follows only if gap work adds scenarios (gap 1 to spec secret.md) or question 6 moves the host requirement out of spec pool.md.
