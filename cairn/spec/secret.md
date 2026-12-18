---
cairn: spec
capability: secret
status: current
---

# Secrets

The credentials a binding asks of its host when it opens a session, and the refusals it tells the host of.

### Requirement: Secrets asked of the host

A binding SHALL name each secret of its configuration by a `PimSecretKey`, which the host assigns and the library never reads. It SHALL ask the value with `PimSecretGet` only when it needs it, when a session opens and before it connects, and a session it keeps SHALL ask nothing. The host SHALL answer `Ok` with the value, or an error coded `PimErrorCode::Secret` when it cannot obtain it; how it obtains the value, and whether it keeps it, are its own.

#### Scenario: A session opened twice
- GIVEN an IMAP backend whose SASL user names the key 1
- WHEN its session opens, then is asked again while kept
- THEN `PimSecretGet` of key 1 is asked once, before the connection

### Requirement: A refused secret told to the host

A binding whose server refused the credentials (IMAP `NO` to the authentication, an SMTP rejection, JMAP HTTP 401) SHALL ask `PimSecretForget` with the key of the refused secret, and SHALL ask it on no other failure. Gmail and Microsoft Graph SHALL ask it never.

#### Scenario: A refused authentication
- GIVEN an SMTP backend whose SASL user names the key 1
- WHEN the server rejects AUTH
- THEN the stream is closed and `PimSecretForget` of key 1 is asked

### Requirement: One slot for the secret requests

`PimSecretGet` and `PimSecretForget` SHALL route to the one slot `PimSecretSlot`, so that one module of the host, serving `PimSecretVocab`, answers both.

#### Scenario: A host's catalogue
- GIVEN an `app!` catalogue holding one module serving `PimSecretVocab`
- WHEN a binding asks `PimSecretGet` then `PimSecretForget`
- THEN that module answers both
