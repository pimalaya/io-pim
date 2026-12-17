---
cairn: change
id: secrets-asked-of-the-host
status: active
created: 2026-12-17
---

# Secrets asked of the host

## Why

io-pim declared `#![no_std]` but linked std unconditionally (`extern crate std;` in src/lib.rs) for one reason: src/secret.rs kept a secret memo, `PimSecretMemo = Mutex<HashMap<Vec<String>, SecretString>>`, and `PimSecret::get` ran the secret command itself through io-process's `ProcessExec`. That duplicated pimalaya-config's `Secret` and `SecretResolver`, which Himalaya already used: Himalaya resolved every secret when it opened an account, stuffed each command's value into io-pim's memo and wrapped it as `PimSecret::Command`. Two memos, two resolution paths, and a library that was not no_std.

## Owner rulings, 2026-12-17

How a secret is obtained is outside the library, exactly like sessions. The binding asks for a secret by a coroutine break when it needs it (at session open, before authenticating), and the host answers then; the host holds the reuse logic. Nothing is resolved ahead. The business level keeps only "get secret K" and "forget K".

## What

1. src/secret.rs keeps only vocabulary: `PimSecretKey`, a newtype over `u32`, opaque to the library, which the host assigns to each secret of an account when it builds the binding configurations; `PimSecretGet` (params the key, output `Result<SecretString>`, a failed resolution answered with `PimErrorCode::Secret`); `PimSecretForget` (params the key, output `()`), asked by a binding after an authentication refusal. Both route to one slot, `PimSecretSlot`, so that one host module serves them, and `PimSecretVocab` (with `PimSecretYield` and `PimSecretOutput`) is that module's vocabulary.
2. `PimSecret`, `PimSecretMemo`, the `Mutex` and `HashMap`, `extern crate std` and the io-process dependency are deleted. Every dependency was already no_std (io-free, io-sasl, mime-rs, chrono without defaults, secrecy): io-pim now builds for a target without std.
3. `PimSasl` stays: mechanism, user, and a `PimSecretKey` where `PimSaslUser` held a `PimSecret`; `creds()` asks `PimSecretGet`, then builds the `io_sasl::Sasl`, bound by `Yields<PimSecretGet>` in place of `Yields<ProcessExec>`.
4. CI: .github/workflows/tests.yml (io-pim had none) runs the family's shared tests and builds the crate for `thumbv7em-none-eabi` and `wasm32v1-none`, two targets without std.

## Breaking

`PimSecret` and `PimSecretMemo` are gone; `PimSaslUser::secret` is a `PimSecretKey`; `PimSasl::creds` is bound by `Yields<PimSecretGet>`. A binding asks `PimSecretGet` where it called `PimSecret::get`, and asks `PimSecretForget` where it called `forget`. A host serves `PimSecretSlot` with a module of its own (Himalaya's answers through pimalaya-config's `SecretResolver`).

## Follow-ups in the other repositories

- io-imap, io-smtp, io-jmap: the pim configs carry a `PimSecretKey`, the session asks `PimSecretGet` before connecting and `PimSecretForget` after a refused authentication (IMAP `NO`, SMTP rejection, JMAP HTTP 401).
- io-gmail, io-msgraph: the token is a `PimSecretKey` asked when the session is built; neither forgets (v3 behaviour).
- pimalaya-config: `SecretResolver::forget`, the host's side of `PimSecretForget`.
- Himalaya: the App's secret module answers both requests through the account's `SecretResolver`; the ahead-of-time resolution and the shared memo are gone.
