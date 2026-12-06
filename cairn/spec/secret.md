---
cairn: spec
capability: secret
status: current
---

# Secrets

The credentials a backend resolves itself, when it opens a session, through sources yielding only I/O requests.

### Requirement: Secrets resolved inside I/O-free

A secret SHALL be resolved by a coroutine over its backend's vocabulary yielding only I/O leaves, only when a backend needs it, and read again after `forget`. A memo SHALL keep the value of a command once resolved, so a resolution starting after it takes the value without running the command again, however many backends name it; two resolutions running at once may both run the command, the memo being locked around its reads and writes only, not across the command.

#### Scenario: Two backends, one command
- GIVEN two backends of an account whose passwords name the same command, one memo
- WHEN both authenticate
- THEN the command runs once
