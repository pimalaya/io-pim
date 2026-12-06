---
cairn: delta
change: send-through-bound-layers
---

This change was abandoned, superseded by capability-catalogue: what follows describes the removed design (domain requests `PimMailSubmit` and `PimMailAdd`, a reply saying whether the copy was filed, bindings of endpoints) and will never be folded. io-pim now has `PimMailSubmitParams` and `PimMailSubmitOutput` (src/mail/submit.rs), whose output carries the `copy_id` of a copy the backend filed, and `pim_mail_send` decides the filing from the capabilities the backends state (`mail.submit.copy`, src/mail/send.rs).

## ADDED Requirements

### Mail submission

- io-pim SHALL name a domain request after each pimdir capability it serves: `PimMailSubmit` for `mail.submit`, `PimMailAdd` for `mail.message.add`.
- `PimMailSubmit` SHALL reply whether the backend filed the copy itself (`mail.submit.copy`).
- `pim_mail_send` SHALL submit, then file the copy in the asked collection unless the backend filed it, and SHALL report a failed copy after a successful submission apart from a failed submission.

### Bindings

- A binding SHALL list endpoints in the application's order of preference, per domain request.
- Binding an endpoint whose scheme no layer serves for that request SHALL fail before any I/O.
- A layer answering `Unsupported` SHALL pass the request to the next endpoint; any other result SHALL end the request.

## MODIFIED Requirements

## REMOVED Requirements
