---
cairn: delta
change: backends-with-their-own-network
---

## ADDED Requirements

### Requirement: A send asks capabilities of the application's backends

`pim_mail_send` SHALL take the application's backends in its order of preference. A copy asked, the first backend stating both `mail.submit` and `mail.submit.copy` SHALL submit and file it; otherwise the first stating `mail.submit` SHALL submit, and the first stating `mail.message.add` SHALL add the copy once sent. A send SHALL fail only when its submission fails; a copy no backend could file SHALL come back as `Unfiled`. `pim_mail_send_check` SHALL name, before any I/O, the capability no backend states: `mail.submit`, or with a copy and no filing submitter, `mail.message.add`.

#### Scenario: One backend submitting and adding
- GIVEN one backend stating `mail.submit` and `mail.message.add`
- WHEN a message is sent with a copy in `Sent`
- THEN that backend submits it, then adds the copy

#### Scenario: Two backends alike
- GIVEN two backends stating `mail.submit`, the first given also stating `mail.message.add`
- WHEN a message is sent with a copy
- THEN the first submits and adds, the second is asked nothing

## MODIFIED Requirements

## REMOVED Requirements

### Requirement: A send has a sender and a store

`PimMailSendRole` and the sender and store arguments go: a send asks capabilities of the backends it is given.
