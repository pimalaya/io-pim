---
cairn: tasks
change: endpoints-by-delegation
---

- [x] Sandbox, layers held against a local Stalwart (himalaya-sandbox 0b9811a to f99e585, 2026-12-19)
- [x] Sandbox, a pool of clients on threads and on tokio tasks (5e0adfc, b895926, 2026-12-19)
- [x] Rulings of 2026-12-19: backends apart from accounts, override or first declaring, generated enum, client and pool, two trait variants
- [x] Owner answers the eleven open points; the-account-layer superseded in part
- [x] io-pim: capability list macro (two variants, endpoint traits, run methods, delegation)
- [x] io-pim: `PimEndpoint`, secret source, `PimBackends` with overrides, send composition
- [x] io-pim: `PimClient`, `PimPool` behind `std`, `MessageFile`, `KEEP`, in-use mark, `supports(&self)`
- [ ] io-pim tests: coroutines by hand; Stalwart integration (one session for two calls, command secret once, send with copy, pool on threads, pool on tokio)
- [ ] Bindings: the seven against the new io-pim; io-smtp `KEEP`; `MessageFile` declarations; io-maildir support from the configuration
- [ ] Aggregation crate: `Backend`, `BackendKind`, delegation, feature matrix, routing test
- [ ] Himalaya: `HimalayaBackend` with pimdir, v3 TOML mapping, commands, raw clients, glue deleted
- [ ] Himalaya gate: Stalwart parity container recreated; v3 parity local, HTTP, Stalwart; tests; clippy sets
- [ ] io-pim-account retired, the-account-layer closed
- [ ] CHANGELOGs, specs folded, logs written in every repository moved
- [ ] Git grant: push, pins and relock in one go
