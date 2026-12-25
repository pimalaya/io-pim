---
cairn: spec
capability: session
status: current
---

# Sessions

The session a backend keeps between calls, and what an application keeps across its commands.

### Requirement: An endpoint holds a backend's session and secret

`PimEndpoint` SHALL hold a binding's configuration, its secret source and the session it opened; the password a command resolved SHALL live in the memo of the `PimBackends` running it (`PimMemo`, keyed by the command), shared by every endpoint of that account and lent to each call. Running a capability on it, or opening it ahead of any call (`PimRun::open`), SHALL open the session when absent, reading the secret from the memo or resolving it there. A session opened ahead SHALL stay open until the next call or its closing, a binding keeping none included, so a caller can run the binding's own commands on it, and SHALL be opened again when it reads as lost. The session SHALL be closed after a call when the call failed, when the session reads as lost, or when the binding keeps none (`PimBackend::KEEP`, false for SMTP). A server refusing the password (`Secret`) SHALL remove it from the memo, for every endpoint sharing it; when else to clear the memo is the application's choice. The session SHALL be marked in use during a call, and a call finding it still marked, the previous one dropped half-way, SHALL close it before opening another.

#### Scenario: Two calls on one session
- GIVEN an IMAP endpoint whose secret is a command
- WHEN two capabilities run on it in a row
- THEN one session serves both and the command runs once

#### Scenario: A session opened ahead
- GIVEN an SMTP endpoint, whose binding keeps no session
- WHEN it is opened twice, then a message submitted
- THEN one session is opened, serves the submission and is closed after it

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

### Requirement: Clients run in series or in parallel

`PimClient` SHALL pair an app with its backends, the sessions living in the state of the app that opened them (its streams and buffers, which a host may lend to one app after another); in series one client serves one use. Behind `std`, `PimPool` SHALL lend interchangeable clients, each with its own app, to threads or async tasks, opening one when none is idle.

#### Scenario: A pool on four threads
- GIVEN a pool of IMAP clients whose secret is a command
- WHEN four threads list envelopes three times each
- THEN at most four sessions serve the twelve lists and the command runs once per session

#### Scenario: A pool on tokio tasks
- GIVEN the same pool over an async app
- WHEN four tasks spawned on a multi-thread runtime list envelopes through `PimRunAsync`
- THEN the lists succeed, the futures being `Send`
