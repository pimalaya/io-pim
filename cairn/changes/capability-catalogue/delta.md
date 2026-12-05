---
cairn: delta
change: capability-catalogue
---

## ADDED Requirements

### Requirement: A catalogue of capabilities

io-pim SHALL name each capability as a `const` string pimdir STORAGE.md Annex B defines, and SHALL expose one trait `Pim` holding a method per capability, every method defaulting to `PimError::Unsupported` having done nothing the request asked. No method SHALL name a protocol, a session or an io-free `Io`. Generated code SHALL call every method by its full path.

#### Scenario: A capability added
- GIVEN a backend implementing `Pim` before a capability was added, and an application with a trait of its own holding a method of the new name
- WHEN io-pim adds the capability in a 0.1.z release
- THEN both compile unchanged, and the backend answers the new capability `Unsupported`

### Requirement: A backend states what it implements

A backend written through `pim_impl!` SHALL state, through `capabilities()`, exactly the capabilities whose methods it maps.

#### Scenario: SMTP states submission only
- GIVEN io-smtp's backend mapping `mail_submit` only
- WHEN an application reads its capabilities
- THEN it gets `["mail.submit"]`, and `mail_message_add` answers `Unsupported`

### Requirement: Needs checked before any I/O

`pim_mail_send_check` SHALL refuse, before any I/O, a sender lacking `mail.submit`, and a copy asked of a sender lacking `mail.submit.copy` with a store lacking `mail.message.add`, naming the capability and the role.

#### Scenario: A copy nobody can file
- GIVEN an SMTP sender and a store stating nothing, a copy asked
- WHEN the send is checked
- THEN the check fails naming `mail.message.add` of the store, and no connection is opened

### Requirement: A copy filed once

`pim_mail_send` SHALL name the copy to a sender stating `mail.submit.copy`, else add it to the store after the send, and SHALL report a copy failing after a successful send without sending again.

#### Scenario: The copy fails
- GIVEN an SMTP sender and a store failing its addition
- WHEN a message with a copy is sent
- THEN the send succeeds reporting the unfiled copy, and the message was submitted once

### Requirement: Secrets resolved inside I/O-free

A secret SHALL be resolved by a coroutine over its backend's vocabulary yielding only I/O leaves, only when a backend needs it, at most once per memo however many backends name it, and read again after `forget`.

#### Scenario: Two backends, one command
- GIVEN two backends of an account whose passwords name the same command, one memo
- WHEN both authenticate
- THEN the command runs once

### Requirement: One pool for one or many

`PimPool` SHALL give a single instance until one was put back warm, then at most its maximum, idle ones first, and SHALL give back to the host the instances it does not keep.

#### Scenario: First authentication failing
- GIVEN a pool of maximum four, no instance warm, a wrong password
- WHEN a batch of ten jobs takes its instances
- THEN one instance tries and fails, and no other authenticates

### Requirement: A host forgets a closed handle

A host SHALL remove a handle's read buffer when it answers its `NetClose`, and SHALL run an instance's requests on the host that opened its handles.

#### Scenario: Three instances on three threads
- GIVEN three hosted instances on three threads pulling one queue
- WHEN each sends its messages
- THEN every message leaves once, each on its own instance's session
