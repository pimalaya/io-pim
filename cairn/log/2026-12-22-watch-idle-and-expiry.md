---
cairn: log
change: watch-idle-and-expiry
landed: 2026-12-22
---

# The watch's IDLE renewal, and what an expired cursor emits

`PimWatchParams` gains `idle`, how long one wait for the server lasts before it is renewed (an IMAP IDLE), the binding's own default when `None`, ignored by a binding whose wait needs no renewal and when polling: an application keeps its configured renewal (Carillon's `imap.watch.idle.timeout`) through `PimWatch` without a field on the binding's configuration, whose struct literals stay as they were. The rule for a cursor a backend no longer follows from is stated whole in `PimWatch`'s documentation and the spec: the binding emits the difference when the old cursor's ids still name the same items (an expired JMAP state, a DAV sync token), and takes the new reading silently when they do not (an IMAP mailbox recreated under another UIDVALIDITY, io-imap's watch-on-events). Trivial change, no proposal. Capability moved: watch.
