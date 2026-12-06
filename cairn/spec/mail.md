---
cairn: spec
capability: mail
status: current
---

# Mail

The mail domain coroutines over the application's backends: sending a message and filing its copy, each checked before any I/O.

### Requirement: Needs checked before any I/O

`pim_mail_send_check` SHALL take the application's backends and SHALL name, before any I/O, the capability no backend states: `mail.submit`, or, a copy asked and no backend stating both `mail.submit` and `mail.submit.copy`, `mail.message.add`. `PimMailSendMissing` SHALL carry that capability only, a send having no sender or store role.

#### Scenario: A copy nobody can file
- GIVEN one backend stating `mail.submit` only, a copy asked
- WHEN the send is checked
- THEN the check fails naming `mail.message.add`, and no connection is opened

### Requirement: A copy filed once

`pim_mail_send` SHALL take the application's backends in its order of preference. A copy asked, the first backend stating both `mail.submit` and `mail.submit.copy` SHALL submit and file it; otherwise the first stating `mail.submit` SHALL submit, and the first stating `mail.message.add` SHALL add the copy once sent. A send SHALL fail only when its submission fails; a copy no backend could file SHALL come back as `Unfiled`, the message never sent again.

#### Scenario: One backend submitting and adding
- GIVEN one backend stating `mail.submit` and `mail.message.add`
- WHEN a message is sent with a copy in `Sent`
- THEN that backend submits it, then adds the copy

#### Scenario: Two backends alike
- GIVEN two backends stating `mail.submit`, the first given also stating `mail.message.add`
- WHEN a message is sent with a copy
- THEN the first submits and adds, the second is asked nothing

#### Scenario: The copy fails
- GIVEN a backend stating `mail.submit` and another stating `mail.message.add` whose addition fails
- WHEN a message with a copy is sent
- THEN the send succeeds reporting the unfiled copy, and the message was submitted once

### Requirement: The message lent

The params of `mail.submit`, of `mail.message.add` and of a send SHALL borrow the bytes of the message (`message: &[u8]`), and `pim_mail_send` SHALL hand each backend the bytes its caller holds, copying none. A backend needing bytes of its own, or bytes changed (a `Bcc` field removed from what it transmits), SHALL make that copy itself, and only then.

#### Scenario: A send with a copy
- GIVEN one backend stating `mail.submit` and `mail.message.add`
- WHEN a message is sent with a copy
- THEN the submission and the addition are both handed the bytes at the address the caller holds them
