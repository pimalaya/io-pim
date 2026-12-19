---
cairn: delta
change: endpoints-by-delegation
---

Written against io-pim's spec as folded on 2026-12-18; the-account-layer's delta is not folded and its account, session and secret requirements, meant for io-pim-account, are superseded by these.

## ADDED Requirements

### Requirement: Capability traits in a Send and a local variant

Each capability SHALL come as a trait whose futures are `Send` and a local variant without that bound, every implementer of the first implementing the second.

#### Scenario: A backend not Send
- GIVEN a backend whose future holds an `Rc` across an await
- WHEN it implements the local variant only
- THEN a blocking run serves it and a spawn on a multi-thread runtime refuses it at compile time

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

### Requirement: Capabilities delegated over an enum of backends

io-pim SHALL provide a macro implementing every capability and `supports` on an enum of endpoints, each handing the call to the variant it holds; a variant compiled out SHALL need no other change.

#### Scenario: A build without IMAP
- GIVEN an enum with IMAP, SMTP and Maildir variants, IMAP under a feature turned off
- WHEN the crate builds
- THEN the enum serves every capability through SMTP and Maildir only

### Requirement: Backends keyed and ordered, capabilities routed

Backends SHALL be held in an ordered map keyed by a user-chosen id. Running a capability SHALL run it on the backend named for it when an override names one, else on the first backend declaring it, and SHALL answer `Unsupported` before any I/O when none does.

#### Scenario: A capability only the second backend serves
- GIVEN backends IMAP then Maildir, and a capability only Maildir declares
- WHEN the capability runs
- THEN Maildir serves it and IMAP opens no session

#### Scenario: An override
- GIVEN backends IMAP then Maildir, both declaring envelope listing, and envelope listing overridden to the Maildir's id
- WHEN envelopes are listed
- THEN Maildir serves the listing

### Requirement: A send files its copy where it can

A send SHALL submit on the backend routed for submission and file the copy on the sender when it declares filing, else on the backend routed for filing; a failed filing SHALL leave the send successful and report the copy unfiled.

#### Scenario: SMTP and IMAP
- GIVEN backends IMAP then SMTP
- WHEN a message is sent with a copy to `sent`
- THEN SMTP submits and IMAP files the copy, its id returned

### Requirement: Clients run in series or in parallel

io-pim SHALL provide a client pairing a host with a backend, and behind `std` a pool lending interchangeable clients, each with its own host, to threads or async tasks.

#### Scenario: A pool on four threads
- GIVEN a pool of IMAP clients whose secret is a command
- WHEN four threads list envelopes three times each
- THEN four sessions serve the twelve lists and the command runs four times
