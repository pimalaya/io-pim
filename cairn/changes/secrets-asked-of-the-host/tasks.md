---
cairn: tasks
change: secrets-asked-of-the-host
---

- [x] Owner rulings (2026-12-17)
- [x] src/secret.rs: `PimSecretKey`, `PimSecretGet`, `PimSecretForget`, `PimSecretSlot`, `PimSecretVocab`; `PimSecret` and `PimSecretMemo` deleted
- [x] `PimSasl::creds` asks `PimSecretGet`; `PimSaslUser::secret` is a key
- [x] `extern crate std` and the io-process dependency removed
- [x] Unit tests: the credentials ask the secret of their key, ANONYMOUS asks none
- [x] No_std build for `thumbv7em-none-eabi` and `wasm32v1-none`, seen failing on the previous code (`can't find crate for std`)
- [x] CI workflow with the no_std build
- [x] Bindings moved (io-imap, io-smtp, io-jmap, io-gmail, io-msgraph), Himalaya the host, pimalaya-config `SecretResolver::forget`
- [x] Gate: fmt, clippy on all targets, tests; Himalaya parity against v3 (http 332/332, local 1450/1456 as before, Stalwart partial 1230/1230, stopped by the owner)
- [x] Spec folded (secret; the Credentials paragraph of src/lib.rs was already written), log written, landed as superseded in part by the-account-layer (2026-12-18)
