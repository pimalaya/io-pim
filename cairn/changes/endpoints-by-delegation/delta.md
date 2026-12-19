---
cairn: delta
change: endpoints-by-delegation
---

Written against io-pim's spec as folded on 2026-12-18; the-account-layer's delta is not folded and its account, session and secret requirements, meant for io-pim-account, are superseded by these.

## ADDED Requirements

### Requirement: An endpoint holds a backend's session and secret

io-pim SHALL provide an endpoint holding a binding's configuration, its secret source, the session it opened and the resolved secret. Running a capability on it SHALL open the session when absent, resolving the secret once, keep the session unless it reads as lost, and forget the secret when the backend refuses it.

#### Scenario: Two calls on one session
- GIVEN an IMAP endpoint whose secret is a command
- WHEN two capabilities run on it in a row
- THEN one session serves both and the command runs once

#### Scenario: A refused secret
- GIVEN an IMAP endpoint whose command prints a wrong password
- WHEN two capabilities run on it in a row
- THEN both fail coded `Secret` and the command runs twice

### Requirement: Capabilities delegated over an application's enum

io-pim SHALL let an application derive, on its enum of endpoints, every capability and `supports`, each handing the call to the variant it holds; a variant compiled out SHALL need no other change.

#### Scenario: A build without IMAP
- GIVEN an enum with IMAP, SMTP and Maildir variants, IMAP under a feature turned off
- WHEN the application builds
- THEN the enum serves every capability through SMTP and Maildir only

### Requirement: Capabilities routed by declaration

Running a capability on an account SHALL run it on the first of its backends declaring it, verbs taking or returning ids on the account's storage (the first declaring envelope listing), and SHALL answer `Unsupported` before any I/O when none does.

#### Scenario: A verb only the second backend serves
- GIVEN an account listing IMAP then Maildir, and a verb only Maildir declares that carries no id
- WHEN the verb runs
- THEN Maildir serves it and IMAP opens no session

### Requirement: A send files its copy where it can

A send SHALL submit on the first backend declaring submission and file the copy on the sender when it declares filing, else on the first backend that does; a failed filing SHALL leave the send successful and report the copy unfiled.

#### Scenario: SMTP and IMAP
- GIVEN an account listing IMAP then SMTP
- WHEN a message is sent with a copy to `sent`
- THEN SMTP submits and IMAP files the copy, its id returned
