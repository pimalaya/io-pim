---
cairn: delta
change: borrow-the-message
---

## ADDED Requirements

### Requirement: The message lent

The params of `mail.submit`, of `mail.message.add` and of a send SHALL borrow the bytes of the message (`message: &[u8]`), and `pim_mail_send` SHALL hand each backend the bytes its caller holds, copying none. A backend needing bytes of its own, or bytes changed (a `Bcc` field removed from what it transmits), SHALL make that copy itself, and only then.

#### Scenario: A send with a copy
- GIVEN one backend stating `mail.submit` and `mail.message.add`
- WHEN a message is sent with a copy
- THEN the submission and the addition are both handed the bytes at the address the caller holds them

### Requirement: Params borrowing what they carry

The params type of every method of the catalogue SHALL take exactly one lifetime, that of the data it borrows. The catalogue SHALL name each params type without it, `Pim`, `pim_impl!` and `pim_backend!` writing it themselves. A backend keeping something of the params past the call SHALL copy it.

#### Scenario: A backend recording what it served
- GIVEN a backend keeping the submissions it served
- WHEN it is handed the params of one
- THEN it copies the fields it keeps, the params ending with the call

## MODIFIED Requirements

## REMOVED Requirements
