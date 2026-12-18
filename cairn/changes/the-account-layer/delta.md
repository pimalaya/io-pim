---
cairn: delta
change: the-account-layer
---

Written against io-pim's spec once apps-only-declare and secrets-asked-of-the-host are folded (step 0): capability.md, session.md, secret.md and mail.md. The requirements leaving io-pim land in io-pim-account's own cairn (account, session, secret, send).

## ADDED Requirements

### Requirement: One params and one output per capability

io-pim SHALL define, for each capability, one params struct and one output struct, and each capability trait SHALL be implemented on a binding's configuration type with an associated `Session`, its method taking the configuration, the `Io` token, the session lent and the params.

#### Scenario: Listing envelopes
- GIVEN io-imap's configuration and an opened IMAP session
- WHEN envelopes are listed with `PimEnvelopeListParams`
- THEN io-imap answers `PimEnvelopes` on that session, opening nothing

### Requirement: A lent session is never reopened

A binding SHALL never open, reopen or close a session it was lent; its session type SHALL tell whether it was lost and list its handles, and its error SHALL keep the code of what failed.

#### Scenario: A stream failing mid-command
- GIVEN an IMAP session whose stream fails during `FETCH`
- WHEN the capability returns
- THEN the error keeps its code and the session reads as lost

## REMOVED Requirements

### Requirement: An application's backends as one enum

Moved to io-pim-account.

### Requirement: A session opened, kept alive and lost

Moved to io-pim-account as the session module.

### Requirement: Secrets asked of the host

A binding gets clear credentials; secrets move to io-pim-account.

### Requirement: A refused secret told to the host

Moved to io-pim-account: a refusal forgets the memoised secret there.

### Requirement: One slot for the secret requests

Moved to io-pim-account.

### Requirement: Capabilities run on an App

`PimRun` goes: an application runs io-pim-account's coroutines with `app.run`.

### Requirement: Needs checked before any I/O

Moved to io-pim-account with the send composition.

### Requirement: A copy filed once

Moved to io-pim-account with the send composition.
