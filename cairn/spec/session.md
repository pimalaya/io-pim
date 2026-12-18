---
cairn: spec
capability: session
status: current
---

# Sessions

The session a backend keeps between calls, and what an application keeps across its commands.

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
