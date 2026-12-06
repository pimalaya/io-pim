---
cairn: change
id: bound-layers-end-to-end
part: report
---

# Report, 2026-12-04

## Answers

1. A layer gets a typed configuration and a session from the application with no shared configuration type and no backend match. The SMTP layer asks `SmtpPimConfigGet`, `SmtpPimSessionTake` and `SmtpPimSessionPut` (requests io-smtp would define), and the application answers them from its own `smtp` block with `.into()` and from its own pool. The binding resolves the capability first; only the retained backend's configuration is converted, when its layer runs.
2. Per protocol compiled in, the application writes:
   - SMTP, with sessions, about 45 lines: 3 vocabulary entries, a registry entry (5), a `From` from its configuration block (20, the transport choice included), three host arms (12), and closing its sessions at exit (6);
   - sendmail, without sessions, about 17 lines: 1 vocabulary entry, a registry entry (5), a `From` (7), one host arm (4).
   Shared by all protocols: the preference lists (2 lines each), `bindings` (20), the kinds the account configures (one line per backend), the host loop and the network answers (35, which belong in pimalaya-stream as `NetHost::answer`).
3. The whole chain runs. tests/send.rs reads a Himalaya-shaped account from TOML, binds it, runs `pim_mail_send` through `pim_mail_bound`, resolves the password from a command, and talks to a loopback SMTP server through `NetHost`. Live, against Fastmail's SMTP over implicit TLS, two messages left on one session, the password resolved once from `pass`.

## What the trial showed

- **Sessions live with the read buffers.** A session is a handle plus the bytes its stream already read, so the host keeps its `ReadBuffers` beside its pool and lends them to each pump (`Pump::new(.., &mut buffers)`, which io-free already allows). A host dropping its buffers between sends cannot reuse a session.
- **A kept session is checked with a harmless command** (SMTP `RSET`) and reopened when it fails: nothing was handed over on it yet, so the reopen is safe. A session failing during a send is closed, never retried.
- **The secret is read only by the retained backend, when it runs**: a backend lower in the list never runs its command. `PimSecret` lives in io-pim because every protocol layer needs it and none should depend on pimalaya-config; the application converts its own secret type into it.
- **`Send` costs nothing.** Adding `Send` to `PimFuture` needed no other change: io-free's futures are `Send` whenever their data is, and the whole bound send is `Send` (checked by a test).
- **The user's override is a plain list.** `message.send.backends` replaces the application's preference; a backend there that no layer serves for the request is refused at bind time.

## Tests

tests/send.rs, 14 tests passing, 1 live test ignored by default:
- SMTP with a password from a command, then the copy added;
- two sends on the session the host keeps (one EHLO, one AUTH, one RSET, two MAIL FROM);
- a session the server dropped, reopened;
- a failing secret command, before any connection;
- the first configured backend of the preference taken;
- the user's list overriding the preference;
- an unconfigured backend left out;
- the earlier behaviours: a backend filing its copy, fallback on `Unsupported` only, a failed copy after a send, nothing serving, a refused binding;
- the bound send is `Send`;
- live (`--ignored`, reading `IO_PIM_LIVE_SMTP_HOST`, `IO_PIM_LIVE_SMTP_LOGIN`, `IO_PIM_LIVE_SMTP_PASSWORD_COMMAND`): two sends to the account itself on one session.

## Open points

- **The protocol requests are per protocol.** Each protocol adds its configuration and session requests to the application's vocabulary and its arms to the host. A `group` per protocol (as `io_free::net_group`) would make it one vocabulary line, the arms staying.
- **The id is unused by a Himalaya-shaped account**, which has one block per kind; an application with several accounts in one host keys its configuration and pool by it.
- **The secret error drops the command's standard error**, so a failing `pass` says only that it failed.
- **The first live run waited 60 seconds then failed on `pass`**, likely a GPG passphrase prompt nobody answered; the second run passed in 4 seconds. A secret command has no timeout of its own.
- Still open from send-through-bound-layers: one allocation per request, sendmail's crate home.

## Addendum, Himalaya

Plugging the chain into Himalaya (its change send-through-io-pim) changed two things here:
- `PimError` carries the backend's error as an `Arc<dyn Error + Send + Sync>` (`PimSource`), never a string, so that an application can downcast it: Himalaya keeps its `recipient-refused` code that way. `PimMailSendCopy` lost `PartialEq` with it.
- `pim_secret_resolve` fails with a typed `PimSecretError`, naming the program and its standard error, never its output. In Himalaya the host resolves the secrets itself, through the resolver its backends share, and hands the layer a `PimSecret::Raw`: secret resolution is host policy, as sessions are.
