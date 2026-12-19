---
cairn: delta
change: endpoints-by-delegation
---

Written against io-pim's spec as folded on 2026-12-18; the-account-layer's delta is not folded and its account, session and secret requirements, meant for io-pim-account, are superseded by these. Target files: capability.md for the traits, the declarations, the routing, the delegation and the runs; session.md for the endpoint and the clients; secret.md for the secret source; mail.md for the send.

## ADDED Requirements

### Requirement: Capability traits in a Send and a local variant

Each capability, and the opening of a session, SHALL come as a trait whose futures are `Send` (`PimEnvelopeList`, `PimSessionOpen`) and a local variant without that bound (`PimEnvelopeListLocal`, `PimSessionOpenLocal`), every implementer of the first implementing the second. Blocking runs SHALL bound on the local variants, async runs on the `Send` ones.

#### Scenario: A backend not Send
- GIVEN a backend whose future holds an `Rc` across an await
- WHEN it implements the local variant only
- THEN a blocking run serves it and a spawn on a multi-thread runtime refuses it at compile time

### Requirement: An endpoint holds a backend's session and secret

`PimEndpoint` SHALL hold a binding's configuration, its secret source, the session it opened and the password resolved. Running a capability on it, or opening it ahead of any call (`PimRun::open`), SHALL open the session when absent, resolving the secret once, and SHALL close the session after the call when the call failed, when the session reads as lost, or when the binding keeps none (`PimBackend::KEEP`, false for SMTP). A server refusing the password (`Secret`) SHALL make the endpoint forget it. The session SHALL be marked in use during a call, and a call finding it still marked, the previous one dropped half-way, SHALL close it before opening another.

#### Scenario: Two calls on one session
- GIVEN an IMAP endpoint whose secret is a command
- WHEN two capabilities run on it in a row
- THEN one session serves both and the command runs once

#### Scenario: A refused secret
- GIVEN an endpoint whose command prints a wrong password
- WHEN two capabilities run on it in a row
- THEN the first fails coded `Secret` and the command runs again for the second

#### Scenario: A failed call
- GIVEN an endpoint keeping a session
- WHEN a capability fails
- THEN the session is closed, the password kept, and the next call opens another

#### Scenario: A call dropped half-way
- GIVEN a call dropped while its session was in use
- WHEN the next call runs
- THEN the session is closed and another opened

### Requirement: The secret of the configuration

The endpoint SHALL take its secret as pimalaya-config's `Secret` (raw, or a command run through io-process, its first line kept), so that an application hands its configuration over as it reads it; a command failing SHALL fail the call coded `Secret` with pimalaya-config's text.

#### Scenario: A command secret
- GIVEN the secret `pass show mail`
- WHEN the endpoint opens its session
- THEN the host runs the command and the session opens with the first line it printed

### Requirement: Backends keyed and ordered, capabilities routed

`PimBackends` SHALL hold backends in the order of preference, each under a `BackendId` the user chooses. A capability SHALL run on the backend an override names for it, else on the first backend serving it (`PimSupports`), and SHALL answer `Unsupported` before any I/O when none does. A run routed by several capabilities (a deletion: trash then removal; a flag write: the six flag capabilities) SHALL take the first backend serving any of them, its override keyed by the first.

#### Scenario: A capability only the second backend serves
- GIVEN backends IMAP then Maildir, and a capability only Maildir declares
- WHEN the capability runs
- THEN Maildir serves it and IMAP opens no session

#### Scenario: An override
- GIVEN backends IMAP then Maildir, both declaring envelope listing, and envelope listing overridden to the Maildir's id
- WHEN envelopes are listed
- THEN Maildir serves the listing

### Requirement: Clients run in series or in parallel

`PimClient` SHALL pair an app with its backends, the sessions living in the app that opened them; in series one client serves one use. Behind `std`, `PimPool` SHALL lend interchangeable clients, each with its own app, to threads or async tasks, opening one when none is idle.

#### Scenario: A pool on four threads
- GIVEN a pool of IMAP clients whose secret is a command
- WHEN four threads list envelopes three times each
- THEN at most four sessions serve the twelve lists and the command runs once per session

#### Scenario: A pool on tokio tasks
- GIVEN the same pool over an async app
- WHEN four tasks spawned on a multi-thread runtime list envelopes through `PimRunAsync`
- THEN the lists succeed, the futures being `Send`

## MODIFIED Requirements

### Requirement: A backend declares what it serves

A binding SHALL declare, through `PimCapabilities::CAPABILITIES`, one row per capability it serves or refuses with a reason, as `const` data compiled only with the binding; `PimCapabilities::support` SHALL read them by default, a configuration enabling or disabling a capability overriding it (Maildir's keyword flags, served with the dovecot-keywords file only). A capability it does not declare is not implemented, and `pim_capability_support` SHALL answer `None` for it, except `message.file`, served as `message.add` is when left out.

#### Scenario: SMTP declares sending only
- GIVEN io-smtp's backend
- WHEN an application reads its rows
- THEN it gets `submit` in full and `submit.copy` in part, and `pim_capability_support` answers `None` for `mailbox.list` and `message.file`

### Requirement: An application's backends as one enum

`pim_backend!` SHALL declare an enum of endpoints as written and implement on it every endpoint trait in both variants, the session's closing and keeping, and `PimSupports`, each call handed to the variant held. A variant compiled out SHALL keep the type it names resolvable, aliased to `PimNone`, a configuration serving nothing. io-pim SHALL depend on no binding.

#### Scenario: A variant compiled out
- GIVEN an enum of two variants, the second under a `cfg` turned off and its type aliased to `PimNone`
- WHEN the crate builds
- THEN the enum serves every capability through the first variant

### Requirement: Capabilities run on an App

`PimRun`, implemented for every io-free `Run`, and `PimRunAsync`, for every `RunAsync`, SHALL run each capability over `PimBackends`, routed as above, and the send, the closing and the keeping alive of every session kept.

#### Scenario: A send run on an App
- GIVEN an App and backends IMAP then SMTP
- WHEN `send` runs with a copy asked
- THEN SMTP submits the message, IMAP files the copy, and the App returns `Filed`

### Requirement: Needs checked before any I/O

A send SHALL refuse coded `Unsupported` before any I/O when no backend serves `submit`, or, a copy asked, none serves `message.file`. An application refusing with texts of its own SHALL check `PimBackends::supports` before running.

#### Scenario: A copy nobody can file
- GIVEN backends SMTP alone, a copy asked
- WHEN the send runs
- THEN it refuses naming `message.file`, and no connection is opened

### Requirement: A copy filed once

`send` SHALL submit the message on the backend routed for `submit`, then, a copy asked, file it with the flags given (`PimMessageAdd::message_file`) on that backend when it serves `message.file` (Graph, filing its sends itself), else on the backend routed for `message.file`. A send SHALL fail only when its submission fails; a copy failing SHALL come back as `Unfiled`, the message never sent again. A backend queuing its sends (pimdir) is told the copy by the application before the send.

#### Scenario: A sender and a storage
- GIVEN backends IMAP then SMTP
- WHEN a message is sent with a copy
- THEN SMTP submits, IMAP files the copy, and IMAP is asked no submission

#### Scenario: The copy fails
- GIVEN a sender and a storage whose filing fails
- WHEN a message with a copy is sent
- THEN the send succeeds reporting the unfiled copy, and the message was submitted once

### Requirement: The message lent

`submit`, `message_add`, `message_file` and `send` SHALL borrow the bytes of the message (`message: &[u8]`), and `send` SHALL hand each backend the bytes its caller holds, copying none. A backend needing bytes of its own, or bytes changed (a `Bcc` field removed from what it transmits), SHALL make that copy itself, and only then.

#### Scenario: A send with a copy
- GIVEN backends submitting and filing
- WHEN a message is sent with a copy
- THEN the submission and the filing are both handed the bytes at the address the caller holds them

## REMOVED Requirements

### Requirement: A session opened, kept alive and lost

Replaced by "An endpoint holds a backend's session and secret": `PimKept` is gone, the endpoint keeps the session.

### Requirement: Secrets asked of the host

Replaced by "The secret of the configuration": the endpoint resolves the secret and hands the binding the password in clear.

### Requirement: A refused secret told to the host

Replaced by the endpoint forgetting a password the server refused.

### Requirement: One slot for the secret requests

The secret requests are gone.
