---
cairn: delta
change: secrets-asked-of-the-host
---

## ADDED Requirements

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

### Requirement: No std

io-pim SHALL build for a target without std (`thumbv7em-none-eabi`, `wasm32v1-none`), its dependencies included.

#### Scenario: A build without std
- GIVEN a toolchain holding only `core` and `alloc` for `thumbv7em-none-eabi`
- WHEN `cargo build --target thumbv7em-none-eabi` runs
- THEN it succeeds

## MODIFIED Requirements

## REMOVED Requirements

### Requirement: Secrets resolved inside I/O-free

Removed: the library no longer resolves a secret, runs a command nor keeps a memo. `PimSecret`, `PimSecretMemo` and the scenario "Two backends, one command" go with it; sharing one command's value between the backends of an account is the host's (Himalaya's `SecretResolver`, one per account opened).
