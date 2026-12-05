---
cairn: change
id: backends-with-their-own-network
status: active
created: 2026-12-05
---

# Backends with their own network settings

## Why

The first multi-protocol send through the catalogue, Himalaya's SMTP sender with an IMAP store (io-imap cairn/changes/coroutine-v2, report.md; Himalaya cairn/changes/imap-on-io-free), stopped before any code: an application host answers the network with one pimalaya-stream `NetHost`, which holds one `Tls` and one `Proxy`, and io-free's `NetConnect` carries only a `NetEndpoint`. Every backend of a host thus connects with the same settings, while an application configures them per block: an `imap` block trusting its own CA certificate, or reaching its server through a proxy, would be ignored by an IMAP backend whose host was built from the `smtp` block.

The same run found a second cost: Himalaya holds its own `ImapClientStd` for its reads, so an IMAP backend on the io-pim host opens a second session beside it.

## Owner rulings, 2026-12-05

1. Settings by profile on the connect request (option a): `NetConnect` asks `(NetEndpoint, NetProfile)`, an opaque profile the application assigns; each backend's configuration carries its profile beside its transport; the host keeps one TLS and one proxy per profile, and the profile of each handle for a later TLS upgrade. io-free stays `no_std` and names no TLS type.
2. Applications stop using the std clients: an application is an io-free host, running the coroutines on its own network host. The std clients stay in the libraries, behind their features, for users wanting a client ready to use without io-free.
3. No roles: a send asks capabilities, not a sender and a store (one backend may state several, JMAP submitting and adding alike). `pim_mail_send` and `pim_mail_send_check` stay: a send is still checked up front, before any I/O, that every capability it needs is stated by one of the backends; only `PimMailSendRole` and the two-backend signature go.

## What

1. io-free: `NetProfile` and the new `NetConnect` params; its glossary and spec.
2. pimalaya-stream: `NetHost` holding settings per profile, the profile of each handle kept for `NetTlsUpgrade`.
3. io-smtp and io-imap: the profile in each session's connect options and pim configuration; their std clients pass the default profile.
4. io-pim: `pim_mail_send` and `pim_mail_send_check` over the application's backends (`&mut [B]` and `&[B]`, `B: Pim`, in its order of preference): the first stating `mail.submit` and, a copy asked, `mail.submit.copy` submits and files; otherwise the first stating `mail.submit` submits and the first stating `mail.message.add` files. `PimMailSendMissing` names the capability no backend states; `PimMailSendRole` goes.
5. Himalaya: one io-free host (network per profile, IMAP tags, programs) implementing io-imap's `ImapClient` (its `run` and `handle`), so the IMAP adapter keeps its calls and drops `ImapClientStd`; the backends of the catalogue run on the same host.

## Further rulings, 2026-12-05

4. One session: `ImapPimBackend` takes a session the application opened (its handle and capabilities), and never closes one it did not open.
5. Lines: Himalaya keeps its own copy path until its other stores serve `mail.message.add` through io-pim; the gain of this round is one host and no std client, accepted as such.
6. Order: (1) Himalaya's host implementing `ImapClient`, no library changed; (2) `NetProfile` in io-free, then pimalaya-stream, io-smtp and io-imap; (3) `pim_mail_send` over backends, without roles; (4) `ImapPimBackend` taking an opened session; (5) Himalaya's send and file on the one host. The order of the backends given to a send decides which submits and which files: written in the docs and the spec.
