---
cairn: log
change: contacts-and-calendars
landed: 2026-12-21
---

# Contacts and calendars

io-pim names, types and routes the contacts and calendars of Cardamum and Calendula 1.0.0: twenty capabilities in two domains (`contact`, `calendar`) over the types of `collection`, their 33 keys printed as the applications print them and read back, fourteen error codes. The contract follows the on-endpoints plans of the two applications: an item carries its contents or the store's summary, a page counts places, a listing of events takes a kind and one scope (a page, a window of instants or a `UID`), an update takes the contents its version was read with, a search takes its query as written, and what a backend did beside comes back as notes, on a failure too.

A variant of `pim_backend!` names the domains it delegates, mail alone when it names none, so the mail bindings changed by no line and no macro writes empty impls for them.

An override naming a backend that does not serve the capability is refused by the routing; it opened a session there before, for a call bound to be refused.

Two consumers match io-pim's enums with no wildcard and need an arm before they relock it: io-pimdir's `annex_b_name` (`PimCapability`) and Himalaya's `code` (`PimErrorCode`). No binding serves the new capabilities yet.

Capabilities moved: capability, collection (new), contact (new), calendar (new).
