---
cairn: delta
change: search-evaluated-in-the-binding
---

Target file: mail.md.

## ADDED Requirements

### Requirement: A filter evaluated on a raw message

io-pim SHALL offer, behind the feature `hit`, a function telling whether a raw message with its flags is a hit of a `PimSearchFilter`, its text and address terms matched as pimdir's mail matcher matches them.

#### Scenario: A binding holding raw messages searches

- GIVEN a Maildir or mbox envelope search with a filter
- WHEN the binding reads each message
- THEN it evaluates the filter in its coroutine and yields only filesystem requests

io-pim's spec never named `PimSearchMatch`; its removal shows in io-maildir's and io-mbox's pim.md, whose scenario reads "the search asking the host whether each message is a hit".
