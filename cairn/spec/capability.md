---
cairn: spec
capability: capability
status: current
---

# Capabilities

The capabilities an application reaches, the level a backend serves each at, the enum of an application's backends and the run of the contract on an App.

### Requirement: Capabilities named and levelled

io-pim SHALL name every capability an application reaches as `PimCapability`, its search options as `PimSearchOption`, and print each as its application prints it: the collection by its domain's noun (`mailbox`, `addressbook`, `calendar`), the item by its domain's noun (`message`, `card`, `event`), the rest by pimdir STORAGE Annex B's name (`message.move`, `card.update.if-match`, `envelope.search.sort.newest-first`). A printed name SHALL read back as its capability, and each capability SHALL tell its domain (`PimDomain`: mail, contact, calendar). `PimSupport` SHALL give the level of a capability: `Full`, `Partial`, `Server` (left to what the server advertises once connected) or `None`, each but `Full` with its note. A note SHALL be a short reason or limit a user reads, 50 characters at most, naming no application and no RFC or section number, as an application prints it in a capability listing and as the reason of a refusal.

#### Scenario: A note read as a reason
- GIVEN a backend declaring `vacation` as `None("the auto-reply lives on the provider")`
- WHEN an application refuses `vacation` over it
- THEN the note reads as the reason, 50 characters at most, naming no application and no RFC

#### Scenario: A search option printed
- GIVEN the search option `SortNewestFirst`
- WHEN the capability `Search(SortNewestFirst)` is printed
- THEN it reads `envelope.search.sort.newest-first`

#### Scenario: A calendar key read back
- GIVEN the key `event.update.send-updates` that Calendula 1.0.0 prints
- WHEN it is parsed as a `PimCapability` and printed again
- THEN it reads the same

### Requirement: A backend declares what it serves

A binding SHALL declare, through `PimCapabilities::CAPABILITIES`, one row per capability it serves or refuses with a reason, as `const` data compiled only with the binding; `PimCapabilities::support` SHALL read them by default, a configuration enabling or disabling a capability overriding it (Maildir's keyword flags, served with the dovecot-keywords file only). A capability it does not declare is not implemented, and `pim_capability_support` SHALL answer `None` for it, except `message.file`, served as `message.add` is when left out.

#### Scenario: SMTP declares sending only
- GIVEN io-smtp's backend
- WHEN an application reads its rows
- THEN it gets `submit` in full and `submit.copy` in part, and `pim_capability_support` answers `None` for `mailbox.list` and `message.file`

### Requirement: An application's backends as one enum

`pim_backend!` SHALL declare an enum of endpoints and implement on it every endpoint trait in both variants, the session's opening, closing and keeping, and `PimSupports`, each call handed to the variant held. A variant SHALL name after its type the domains it delegates, mail alone when it names none; a capability of another domain SHALL NOT be served by it, declared by its binding or not, and SHALL be refused coded `Unsupported` before its session opens, so that a binding implements the traits of its own domains only. The traits SHALL NOT be gated by a feature. A variant compiled out SHALL keep the type it names resolvable, aliased to `PimNone`, a configuration serving nothing. io-pim SHALL depend on no binding.

#### Scenario: A variant compiled out
- GIVEN an enum of two variants, the second under a `cfg` turned off and its type aliased to `PimNone`
- WHEN the crate builds
- THEN the enum serves every capability through the first variant

#### Scenario: A mail binding beside a contacts one
- GIVEN an enum of a mail binding implementing no contact trait and a contacts binding implementing no mail trait, its variant naming `contact`
- WHEN `card_list` runs on `PimBackends` of the mail binding then the contacts one
- THEN the contacts binding serves it and the mail one opens no session

### Requirement: Capabilities run on an App

`PimRun`, implemented for every io-free `Run`, and `PimRunAsync`, for every `RunAsync`, SHALL run each capability over `PimBackends`, routed as above, and the send, the closing and the keeping alive of every session kept.

#### Scenario: A send run on an App
- GIVEN an App and backends IMAP then SMTP
- WHEN `send` runs with a copy asked
- THEN SMTP submits the message, IMAP files the copy, and the App returns `Filed`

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

### Requirement: Capability traits in a Send and a local variant

Each capability, and the opening of a session, SHALL come as a trait whose futures are `Send` (`PimEnvelopeList`, `PimSessionOpen`) and a local variant without that bound (`PimEnvelopeListLocal`, `PimSessionOpenLocal`), every implementer of the first implementing the second. Blocking runs SHALL bound on the local variants, async runs on the `Send` ones.

#### Scenario: A backend not Send
- GIVEN a backend whose future holds an `Rc` across an await
- WHEN it implements the local variant only
- THEN a blocking run serves it and a spawn on a multi-thread runtime refuses it at compile time

### Requirement: Backends keyed and ordered, capabilities routed

`PimBackends` SHALL hold backends in the order of preference, each under a `BackendId` the user chooses. A capability SHALL run on the backend an override names for it, else on the first backend serving it (`PimSupports`), and SHALL answer `Unsupported` before any I/O when none does, or when the backend named does not serve it. A run routed by several capabilities (a deletion: trash then removal; a flag write: the six flag capabilities) SHALL take the first backend serving any of them, its override keyed by the first.

#### Scenario: A capability only the second backend serves
- GIVEN backends IMAP then Maildir, and a capability only Maildir declares
- WHEN the capability runs
- THEN Maildir serves it and IMAP opens no session

#### Scenario: An override
- GIVEN backends IMAP then Maildir, both declaring envelope listing, and envelope listing overridden to the Maildir's id
- WHEN envelopes are listed
- THEN Maildir serves the listing

#### Scenario: An override to a backend not serving
- GIVEN a contacts backend, and `card.list` overridden to an IMAP one
- WHEN `card_list` runs
- THEN it fails coded `Unsupported`, and no session is opened
