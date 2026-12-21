---
cairn: log
change: the-trash-resolved-once
landed: 2026-12-21
---

# The trash resolved once

`message_delete` resolved the id `mailbox_trash` had just given, one more listing on a backend resolving names over the network. It now takes that id as it is, which `mailbox_trash` documents: the id `mailbox_resolve` would give. A trash the caller names is resolved as before.

A deletion over IMAP whose marked trash is named by a role word (`Trash`) saves one `LIST`, and one inside Graph's trash one `GET`, against Himalaya v3.0.0. Capability moved: mail.
