---
cairn: tasks
change: two-level-tests
---

# Tasks

## Owner rulings

- [x] Q6 (family): the 18 H rows (tests/catalogue.rs 2, tests/secret.rs 5, tests/send.rs 11) stay in tests/ on the one driver tests/common/mod.rs (ruling 10, 2026-12-14)
- [x] Question 2: the in-process `Pim` test backends of tests/catalogue.rs and tests/send.rs are not fakes (checked 2026-12-14: they answer in process with no I/O, and tests/ holds no `app!` catalogue, so they stand in for no host module)
- [x] Question 3: the macro rows stay in tests/ (owner, 2026-12-14), where they see the expansion from a foreign crate
- [ ] Question 4: the 2 `pim_mail_send_check` rows move alone (backends duplicated) or follow the H rows
- [ ] Question 5: home of the Stalwart send-with-copy and pool tests (Himalaya or io-imap, not io-pim)
- [ ] Question 6: spec pool.md "A host forgets a closed handle" moves to the host's spec
- [ ] Question 7: add the hand-driven unit test of two memo resolutions running at once
- [x] Question 8: no delta.md, no requirement moved (the gap 1 tests pin spec secret.md as written)

## Pure rewrites

- [x] P: move the 4 tests of tests/pool.rs into a closing `#[cfg(test)] mod tests` of src/pool.rs (no helper needed); delete tests/pool.rs
- [ ] U (left for question 4): move `a_send_needs_a_backend_stating_submission` and `a_copy_needs_a_filing_submitter_or_an_adding_backend` into src/mail/send.rs's test module, with the backends they need written through `pim_impl!` and `pim_backend!` inside the crate (per question 4)
- [x] U: `a_backend_states_the_capabilities_it_maps` and `an_enum_with_every_backend_compiled_out_builds` stay in tests/catalogue.rs per question 3
- [x] A test module needing std declares `extern crate std;` itself; nothing is added to src/lib.rs

## Policies, coroutines, orchestrations

- [x] P: nothing to extract, `PimPool::take`, `put` and `drain` are already the pure decision (only the move above)
- [x] C, O: none (library, no fake to replace)
- [x] H: the 18 rows stay in tests/ (Q6); tests/secret.rs keeps `required-features = ["std"]`
- [ ] Unit (per question 7): two `PimSecretMemoCommand` resolutions interleaved by hand both run the command, the memo keeping one value

## Fakes and seams

- [x] Fakes in tests/: none to remove
- [x] Seams in src/: none to remove (0 lines)

## Integration gaps

- [x] Gap 1: tests/ test of `PimSecretCommand` and `PimSecretMemoCommand` through io-process-std (dev-dependency) on real programs: several lines printed, non-zero exit with stderr, a program that cannot start (`status: None`); done 2026-12-14 in tests/process.rs (unix; lines with CRLF, no input read, exit 3 with stderr and stdout kept out, killed by a signal, cannot start, and with `std` a memo running one program once then again after `forget`)
- [ ] Gap 2: `pim_mail_send` with io-smtp and io-imap backends on Stalwart, copy filed to Sent with `\Seen`, then a refused copy reported `Unfiled` (home per question 5)
- [ ] Gap 3: `mail.submit.copy` against Stalwart JMAP or Fastmail once a backend states it (io-jmap has no `pim_impl!` yet)
- [ ] Gap 4: spec pool.md scenarios "First authentication failing" and "Three instances on three threads" on Stalwart (home per questions 5 and 6)

## Gate

- [x] `nix develop --command cargo fmt --check`
- [x] `nix develop --command cargo clippy --all-targets --all-features -- -D warnings` and with the default features
- [x] `nix develop --command cargo test --all-features` and `cargo test`, per-binary counts before (catalogue 4, pool 4, secret 5 with `std` only, send 13; 26 with `--all-features`, 21 default; 3 doctests ignored) and after (lib 4, catalogue 4, process 6 with `std` and 5 without, secret 5 with `std` only, send 13; 32 with `--all-features`, 26 default; 3 doctests ignored), every test accounted for (pool 4 moved to the lib)
- [x] `cargo deny check`: not configured (no deny.toml)
- [x] Cairn check by hand (no verify.sh): every folder in changes/ has proposal.md with `id`, `status`, `created` and tasks.md

## Land

- [x] Delta only if a requirement moved (gap 1 scenarios in spec secret.md, question 6 in spec pool.md); fold it into spec/
- [x] Log entry cairn/log/2026-12-14-two-level-tests.md with the counts per binary before and after
- [ ] Set `status: landed` once questions 4, 5, 6 and 7 are ruled (the change stays `active`)
