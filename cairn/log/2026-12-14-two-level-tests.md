---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Two test levels, first pass

io-pim follows GUIDELINES tests-002 and the family rulings of io-free cairn/changes/family-two-level-tests. The change stays `active`: questions 4 to 7 of its proposal and gaps 2 to 4 wait on the owner.

The four `PimPool` tests moved from tests/pool.rs into the closing test module of src/pool.rs, unchanged but for `Vec::new()` in place of `vec![]` (the crate is `no_std`). The 18 hand-driven tests and the two macro tests stay in tests/ on the one driver tests/common/mod.rs (ruling 10); the in-process `Pim` backends of tests/catalogue.rs and tests/send.rs are subjects of the generic coroutines, not fakes, since tests/ holds no `app!` catalogue for them to stand in a host of.

The secret commands now also run on a real host: tests/process.rs (unix) puts io-process-std, a new dev-dependency pinned by git as the other family crates are, in an `app!` catalogue and resolves `PimSecretCommand` on real programs (the first of several CRLF lines, no input read, a failure carrying its status and stderr but never its stdout, a program killed by a signal or unable to start having no status), and with `std` a `PimSecretMemoCommand` running its program once for two backends, then again after `forget`.

The three ignored doctests import their macro with `use` instead of naming `io_pim::` inline.

Tests, per binary, before then after: with `--all-features`, lib 0 then 4, catalogue 4 then 4, pool 4 then gone (moved to the lib), process new with 6, secret 5 then 5, send 13 then 13 (26 then 32); with the default features, lib 0 then 4, catalogue 4, pool 4 then gone, process new with 5, send 13 (21 then 26). The 3 doctests stay ignored.

Capabilities moved: none (tests only, spec unchanged).
