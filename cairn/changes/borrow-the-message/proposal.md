---
cairn: change
id: borrow-the-message
status: landed
created: 2026-12-06
---

# Borrow the message

## Why

Sending a message with a filed copy held about five copies of it on `coroutine-v2` (a 25 MB mail held about 125 MB), against two on the masters of the family. One of them was made here: the params of the mail capabilities each owned a `Vec<u8>`, so `pim_mail_send` cloned the message to build the submission (src/mail/send.rs, `params.message.clone()`), and a backend handed `&Params` cloned again whenever the function under it took bytes by value (io-imap src/pim.rs).

Owning was a habit of the hand-written coroutines, where a struct holding its child could not lend it one of its own fields. With `async fn` that limit is gone. Nothing on the path of a send needs bytes of its own: the only change made to a message, the `Bcc` field removed from what SMTP transmits, is already a copy made on need (io-smtp `strip_bcc`), and io-free's rule that a request yielded to the host owns its data is about the write chunks, not about the params.

## Owner ruling, 2026-12-06

Accepted on a prototype over the four repositories (io-pim, io-imap, io-smtp, Himalaya), every local suite green: borrow, since nothing on the path mutates or owns the bytes.

## What

1. `PimMailSubmitParams`, `PimMailMessageAddParams` and `PimMailSendParams` take a lifetime and borrow the message (`message: &'a [u8]`). The other fields stay owned: they are a few short strings.
2. `pim_mail_send` hands the caller's bytes to the submission, then to the addition of the copy, cloning none.
3. The catalogue names each params type in brackets, without its lifetime: a macro cannot add a lifetime to a type it captured whole, nor can the alias `pim_impl!` reads hold an anonymous one. `Pim` and `pim_backend!` write `<'_>`, `pim_impl!` reads `Params<'_>`. Every params type of the catalogue thus takes exactly one lifetime.

## Breaking

The three params types gain a lifetime, and a backend can no longer keep the params it was handed: it copies the fields it keeps. A function mapped through `pim_impl!` compiles unchanged unless it clones or stores its params.

## Follow-ups in the other repositories

io-imap (`imap_message_append` taking `&[u8]`), io-smtp (its submission following the type) and Himalaya (its send functions) each carry a change of the same id.
