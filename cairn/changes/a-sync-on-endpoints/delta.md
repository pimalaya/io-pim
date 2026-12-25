---
cairn: delta
change: a-sync-on-endpoints
---

Target: cairn/spec/mail.md; cairn/spec/sync.md is folded.

## ADDED Requirements

The three requirements of the contract are in cairn/spec/sync.md since 2026-12-25.

### Requirement: A copy or a move names the new ids

In cairn/spec/mail.md. `message_copy` and `message_move` SHALL answer, for each message reached, the id it got in the target when the server states it, and no id otherwise.

#### Scenario: Two copies of one message moved
- GIVEN an IMAP server with UIDPLUS and two messages of the same `Message-ID`
- WHEN both are moved
- THEN each old UID is answered with its own new one

## MODIFIED Requirements

None.

## REMOVED Requirements

None.
