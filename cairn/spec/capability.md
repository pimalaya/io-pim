---
cairn: spec
capability: capability
status: current
---

# Capabilities

The capabilities an application reaches, the level a backend serves each at, the enum of an application's backends and the run of the contract on an App.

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

### Requirement: No std

io-pim SHALL build for a target without std (`thumbv7em-none-eabi`, `wasm32v1-none`), its dependencies included.

#### Scenario: A build without std
- GIVEN a toolchain holding only `core` and `alloc` for `thumbv7em-none-eabi`
- WHEN `cargo build --target thumbv7em-none-eabi` runs
- THEN it succeeds
