---
cairn: change
id: send-through-bound-layers
status: abandoned
created: 2026-12-04
---

# Send through bound layers

Superseded by capability-catalogue (created 2026-12-05), which replaced this change's bindings, layers and domain requests with a catalogue of capabilities behind one trait; closed without landing, its delta never folded.

## Why

Every Pimalaya application (Himalaya, Android, Linux) writes the same business verbs over several backends, and they drift. The io-pim contract trial (branch contract-trial) shared them through a backend trait and three levels of types; it cost 2.7 times the code it replaced and nothing read its abstract level. io-free now makes a coroutine a plain `async fn` over requests, which removes the hand-written state machines that made up a quarter to a half of that cost.

This change tests another shape, on the narrowest domain verb: sending a message.

## What

- Domain requests named after pimdir's capabilities (STORAGE.md, Annex B): `mail.submit` (`PimMailSubmit`), its reply saying whether the backend filed the copy itself (`mail.submit.copy`), and `mail.message.add` (`PimMailAdd`).
- One domain coroutine, `pim_mail_send`: submit, then file the copy unless the backend did, a failed copy after a successful send reported as such.
- Layers: a backend serves a domain request with a coroutine over the application's transport vocabulary, exposed as a function pointer.
- Bindings: the application lists, per domain request, the endpoints in its order of preference; a registry built from its cargo features refuses an endpoint no layer serves before any I/O. A layer answering `Unsupported` (no I/O done) passes to the next endpoint; any other error goes up as is, never retried elsewhere (a send retried elsewhere is a send done twice).
- `pim_mail_bound`: the loop running a domain coroutine, each request answered by the first bound layer serving it.

io-pim depends on io-free only: it knows no protocol crate and forwards no cargo feature. A protocol crate would provide its layers behind a `pim` feature; in this change the SMTP layer lives in a test, over io-smtp's coroutines, so that io-smtp is untouched.

## Questions this change answers

1. Does a domain loop (a pump inside an `async fn`, answering with layers awaited on the transport) run over a real protocol and a real host?
2. Does a registry of function pointers, monomorphised on the application's transport vocabulary, carry the binding with no match on backends in the application?
3. What does the application still write?
