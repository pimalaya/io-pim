---
cairn: tasks
change: contacts-and-calendars
---

- [x] Capability keys, types and error codes read from Cardamum 1.0.0, Calendula 1.0.0 and unfog (2026-12-20)
- [x] Proposal and delta written, amended by the two on-endpoints plans (2026-12-21)
- [x] Owner answers C1 to C5
- [x] `collection` module: collection and item types, params and outputs, notes
- [x] `contact` module: ten capabilities, their traits and local twins, the card search and summary
- [x] `calendar` module: ten capabilities, the listing's kind and scope, `PimSendUpdates`, the event search and summary, the kind read off the lines
- [x] `PimCapability`: 33 variants, keys printed and parsed back, `PimDomain`
- [x] `PimErrorCode`: contact and calendar codes and the four shared ones
- [x] Capability list macro, `PimNone`, the domains of a `pim_backend!` variant
- [x] An override to a backend not serving refused before any session, tested against the old routing
- [x] Unit tests by hand: defaults refuse, keys round-trip, a card capability routed past a mail binding, kinds
- [x] Spec folded (capability.md, new collection.md, contact.md and calendar.md), log written

Followed in changes of their own: the exhaustive matches of io-pimdir and Himalaya, the bindings, the variants of io-pim-backends.
