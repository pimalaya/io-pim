---
cairn: delta
change: send-through-bound-layers
---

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
