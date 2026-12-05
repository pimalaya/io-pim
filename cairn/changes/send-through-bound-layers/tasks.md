---
cairn: tasks
change: send-through-bound-layers
---

- [x] Domain requests `PimMailSubmit` and `PimMailAdd`, the `PimMail` vocabulary and the `PimMailSendIo` capability
- [x] `pim_mail_send`
- [x] Bindings: registry, preference lists, refusal at bind time, fallback on `Unsupported` only
- [x] `pim_mail_bound`
- [x] Tests: SMTP over loopback with `NetHost`, sendmail through `ProcessExec`, a backend filing its own copy, fallback, no fallback after an error, a failed copy, refused bindings
- [x] Report what the application writes
