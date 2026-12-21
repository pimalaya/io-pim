---
cairn: spec
capability: mail
status: current
---

# Mail

Sending a message through an application's sender or storage and filing its copy, each send checked before any I/O; searching envelopes with a filter each backend translates or evaluates; deleting messages through the trash.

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

### Requirement: A search day carries its bounds

`PimSearchFilter::Date`, `AfterDate` and `BeforeDate` SHALL hold a `PimSearchDay`: the calendar day (`NaiveDate`), which a server search translates, and its span in the user's zone, `[start, end)` in Unix seconds, which the application computes when it lowers its query. A backend comparing instants SHALL read the span: `Date` is `start <= t < end`, `AfterDate` is `t >= end`, `BeforeDate` is `t < start`. No zone travels with the filter.

#### Scenario: A day searched in a zone ahead of UTC
- GIVEN a user in Asia/Kolkata searching `date:2026-11-24`
- WHEN a Maildir search compares each message's date
- THEN it keeps the messages sent from 2026-11-24 00:00 to 2026-11-25 00:00 Kolkata time, as v3 did

### Requirement: The filter evaluated by the binding

io-pim SHALL hold no query text and ask no host whether a message is a hit. A binding holding raw messages (Maildir, mbox) or a store (pimdir) SHALL evaluate `PimSearch::filter` itself, through io-pimdir's `pim_search_hit`, which matches each term as pimdir's mail matcher does.

#### Scenario: A Maildir envelope search
- GIVEN a Maildir envelope search with a filter
- WHEN the binding reads each message
- THEN it evaluates the filter in its coroutine and yields only filesystem requests

### Requirement: The trash resolved once

`message_delete` SHALL resolve the trash its params name, and take the id `mailbox_trash` gives as it is when they name none, giving `None` when no mailbox is marked. The messages SHALL be moved to the trash, or expunged when their mailbox is the trash.

#### Scenario: The marked trash
- GIVEN a backend marking the mailbox of id `t1` as its trash
- WHEN messages of `INBOX` are deleted, no trash named
- THEN `INBOX` alone is resolved, and the messages are moved to `t1`
