---
cairn: spec
capability: mail
status: current
---

# Mail

Sending a message through an application's sender or storage and filing its copy, each send checked before any I/O.

### Requirement: Needs checked before any I/O

An application SHALL check the capabilities a send needs against the rows its backends declare (`pim_capability_support`) before any I/O: `submit` of the sender, and, a copy asked, `message.add` of the storage. Which backend sends and which files the copy is the application's decision, io-pim having no sender or store role.

#### Scenario: A copy nobody can file
- GIVEN an account whose storage declares `message.add` as `None`, a copy asked
- WHEN the application checks the send
- THEN it refuses naming `message.add`, and no connection is opened

### Requirement: A copy filed once

`pim_message_send` SHALL submit the message through the sender when given, else through the storage, and SHALL then, with a storage and a copy asked, file the copy in the storage with the flags given (`PimMessageAdd::message_file`, `message_add` unless the backend files a sent copy otherwise). A send SHALL fail only when its submission fails; a copy failing SHALL come back as `Unfiled`, the message never sent again. A storage queuing its sends (pimdir) is told the copy by the application before the send.

#### Scenario: One backend submitting and adding
- GIVEN no sender and a storage submitting and adding messages
- WHEN a message is sent with a copy in `Sent`
- THEN the storage submits it, then files the copy

#### Scenario: A sender and a storage
- GIVEN an SMTP sender and an IMAP storage
- WHEN a message is sent with a copy
- THEN the sender submits, the storage files the copy, and the storage is asked no submission

#### Scenario: The copy fails
- GIVEN a sender and a storage whose filing fails
- WHEN a message with a copy is sent
- THEN the send succeeds reporting the unfiled copy, and the message was submitted once

### Requirement: The message lent

`submit`, `message_add`, `message_file` and `pim_message_send` SHALL borrow the bytes of the message (`message: &[u8]`), and `pim_message_send` SHALL hand each backend the bytes its caller holds, copying none. A backend needing bytes of its own, or bytes changed (a `Bcc` field removed from what it transmits), SHALL make that copy itself, and only then.

#### Scenario: A send with a copy
- GIVEN one backend submitting and adding messages
- WHEN a message is sent with a copy
- THEN the submission and the filing are both handed the bytes at the address the caller holds them
