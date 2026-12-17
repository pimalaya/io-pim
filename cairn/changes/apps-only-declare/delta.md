---
cairn: delta
change: apps-only-declare
---

catalogue.md and pool.md describe the `Pim` trait, `pim_impl!` and `PimPool`, which `d3e4ba1` deleted: their requirements go, and the ADDED ones below land in a new capability.md (capabilities, declarations, the backends enum, `PimRun`) and a new session.md (the session trait and the kept strategy). The send requirements of mail.md move from the deleted `pim_mail_send_check` and `pim_mail_send` to `pim_message_send`.

## ADDED Requirements

### Requirement: Capabilities named and levelled

io-pim SHALL name every capability an application reaches as `PimCapability`, its search options as `PimSearchOption`, and print each by pimdir STORAGE Annex B's name without the domain word (`message.move`, `envelope.search.sort.newest-first`). `PimSupport` SHALL give the level of a capability: `Full`, `Partial`, `Server` (left to what the server advertises once connected) or `None`, each but `Full` with its note.

#### Scenario: A search option printed
- GIVEN the search option `SortNewestFirst`
- WHEN the capability `Search(SortNewestFirst)` is printed
- THEN it reads `envelope.search.sort.newest-first`

### Requirement: A backend declares what it serves

A binding SHALL declare, through `PimCapabilities::CAPABILITIES`, one row per capability it serves or refuses with a reason, as `const` data compiled only with the binding. A capability it does not declare is not implemented, and `pim_capability_support` SHALL answer `None` for it.

#### Scenario: SMTP declares sending only
- GIVEN io-smtp's backend
- WHEN an application reads its rows
- THEN it gets `submit` in full and `submit.copy` in part, and `pim_capability_support` answers `None` for `mailbox.list`

### Requirement: An application's backends as one enum

`pim_backends!` SHALL generate, from one line per backend under its own `cfg`, an enum implementing every capability trait of the contract and `PimSession` for the vocabulary the application names, each call handed to the backend held; a backend not serving a capability SHALL answer it with the contract's `Unsupported` default. The enum SHALL carry `DECLARED`, the name and rows of each backend the build compiles in the order listed, `LEFT_OUT`, the name of each backend the build leaves out, and `name()`. io-pim SHALL depend on no binding.

#### Scenario: A backend left out of the build
- GIVEN an application listing IMAP and JMAP, JMAP's feature off
- WHEN it reads `DECLARED` and `LEFT_OUT`
- THEN `DECLARED` holds IMAP's rows alone and `LEFT_OUT` is `["jmap"]`

#### Scenario: A capability the backend does not serve
- GIVEN the enum holding a send-only backend
- WHEN a mailbox listing is asked of it
- THEN it fails `Unsupported` naming `mailbox list`, having done no I/O

### Requirement: Capabilities run on an App

`PimRun`, implemented for every io-free `Run`, SHALL run each capability of the contract, the session's opening and keeping, and `pim_message_send` blocking on the App, for any backend implementing the capability for the App's vocabulary.

#### Scenario: A send run on an App
- GIVEN an App and a backend submitting and adding messages
- WHEN `pim_message_send` runs on the App with a copy asked
- THEN the backend submits the message, then files the copy, and the App returns `Filed`

### Requirement: A failure kept whole

`PimError` SHALL carry, as its `origin`, the error a backend raised when it keeps one (`PimError::originated`), so that the application gets back the error it raised itself, its own codes included.

#### Scenario: An application's own error
- GIVEN a backend of the application failing with an error of the application's
- WHEN the application reports the contract's error
- THEN it downcasts the origin and gets its error back, code and causes kept

### Requirement: A session opened, kept alive and lost

`PimSession` SHALL let a backend open its session before a command, keep it alive for an idle caller (IMAP `NOOP`) and tell when a failure left it out of step, each a no-op for a stateless backend. `PimKept` SHALL keep one opened value between commands: opened when none is kept, dropped once a command fails or leaves it lost, and dropped once keeping it alive fails.

#### Scenario: A command losing the session
- GIVEN an account kept between two REPL commands over IMAP
- WHEN the first command fails
- THEN the account is dropped, and the next command opens it again

#### Scenario: Nothing kept
- GIVEN no account kept
- WHEN the caller keeps the session alive
- THEN nothing runs and nothing opens

## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: A catalogue of capabilities

Removed: the `Pim` trait and its `const` capability strings were deleted in `d3e4ba1`; the capabilities are `PimCapability`, each served by its own contract trait.

### Requirement: A backend states what it implements

Removed: `pim_impl!` and `capabilities()` were deleted in `d3e4ba1`; a backend declares its rows through `PimCapabilities`.

### Requirement: Params borrowing what they carry

Removed: the params types went with the `Pim` trait; the contract's methods take their arguments directly.

### Requirement: One pool for one or many

Removed: `PimPool` was deleted in `d3e4ba1` and stays out until a pool serves (owner answer Q3, 2026-12-17).

### Requirement: A host forgets a closed handle

Removed: it described the hosts of `PimPool`'s instances; the hosts are io-free's and the bindings'.
