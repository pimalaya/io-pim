---
cairn: tasks
change: bound-layers-end-to-end
---

- [x] `PimFuture` is `Send`
- [x] Backends bound as id and kind, the registry keyed by kind
- [x] `PimSecret` and `pim_secret_resolve`
- [x] tests/backend: the SMTP layer with its configuration and session requests, the sendmail layer with its configuration request, the fake backends
- [x] tests/send.rs: the application, its TOML configuration, its preference lists, its host and session pool
- [x] Tests: two sends on one session, a dropped session reopened, a password from a command, the preference and the user's override, an unconfigured backend left out, the earlier behaviours kept, the whole send `Send`
- [x] Report
- [x] Live: two sends on one session through Fastmail SMTP over implicit TLS, the password from `pass`
