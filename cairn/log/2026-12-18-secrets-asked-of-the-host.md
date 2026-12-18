---
cairn: log
change: secrets-asked-of-the-host
landed: 2026-12-18
---

# Secrets asked of the host

A binding names each secret of its configuration by a `PimSecretKey` the host assigns, asks its value with `PimSecretGet` when a session opens and before it connects, and asks `PimSecretForget` after a refused authentication (IMAP `NO`, SMTP rejection, JMAP HTTP 401; never for Gmail nor Microsoft Graph). Both requests route to `PimSecretSlot`, one host module serving `PimSecretVocab`. `PimSecret`, `PimSecretMemo`, `extern crate std` and the io-process dependency are gone: io-pim builds for `thumbv7em-none-eabi` and `wasm32v1-none`, checked in CI. The code landed on 2026-12-17 (fbb7926); the bindings, pimalaya-config (`SecretResolver::forget`) and Himalaya (its App's `secret` module) moved with it, pinned and pushed on 2026-12-17.

Superseded in part by the-account-layer (owner ruling 4, 2026-12-18): a binding will get clear credentials and the secret requests move to io-pim-account, which will remove "Secrets asked of the host", "A refused secret told to the host" and "One slot for the secret requests" when it lands. "No std" survives.

Folded on 2026-12-18, before apps-only-declare, without a new gate run: the gate recorded on 2026-12-17 (Himalaya parity http 332/332, local 1450/1456, Stalwart partial 1230/1230 stopped by the owner; io-pim tests, clippy and both no_std builds) stands.

Capabilities moved: secret ("Secrets resolved inside I/O-free" removed; "Secrets asked of the host", "A refused secret told to the host", "One slot for the secret requests" added), capability ("No std" added, placed there as a requirement of the whole crate).
