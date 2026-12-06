---
cairn: change
id: bound-layers-end-to-end
status: abandoned
created: 2026-12-04
---

# Bound layers, end to end

Superseded by capability-catalogue (created 2026-12-05), which replaced this change's bindings, layers and secret module with a catalogue of capabilities behind one trait and `PimSecret`; closed without landing, its delta never folded.

## Why

send-through-bound-layers showed a domain coroutine answered by bound layers, but its layers got a bare endpoint string: no configuration, no credentials, a fresh session for every request, and futures that are not `Send`. Those gaps would stop an application from plugging a backend without writing its glue by hand. This change closes them and runs the whole chain, from an application's configuration file to a real SMTP server.

## What

- A layer gets the id of the backend it is bound to, never its configuration. It asks the application for its configuration through a request of its protocol crate, which the application answers with `.into()` from its own configuration block. Only the backend the binding retains is asked, and only when its layer runs.
- A layer asks the application for an open session through requests of its protocol crate (take, put back), and the application decides how many it keeps and for how long. A session failing a harmless check (SMTP `RSET`) is dropped and reopened; nothing is retried after the message was handed over.
- A backend is bound as an id (what the layer asks about) and a kind (what picks the layer). The application builds the list from its own preference, the user's override, and the backends the account configures; the first serving one is taken.
- `PimSecret` and `pim_secret_resolve` in io-pim: a secret written as is or as a command, resolved by the layer through `ProcessExec`, so that a credential is read only by the backend that uses it.
- `PimFuture` is `Send`.

The SMTP and sendmail layers, their configuration and session requests stay in tests (tests/backend), written as io-smtp and a sendmail crate would ship them, so that no other crate changes.

## Questions this change answers

1. Can a layer get a typed configuration and a session from the application with no shared configuration type and no backend match in the application?
2. What does the application write per protocol it compiles in?
3. Does the whole chain run: a TOML account, its bindings, `pim_mail_send`, a session reused across two sends, a password from a command, a real SMTP server?
