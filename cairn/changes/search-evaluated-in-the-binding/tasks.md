---
cairn: tasks
change: search-evaluated-in-the-binding
---

- [x] Owner answers on the open points: the walk in io-pimdir behind `pim` (2026-12-19); a search day carries its bounds (io-pimdir night.md, ruling 8)
- [x] Open point 2 closed: the local parity showed no difference, and `attachment:` and `place:` searches are refused alike by v3 and the new build before lowering, so the lossy lowering is unreachable and no `AttachmentText` variant was added
- [x] io-pimdir: `pim_search_hit(filter, &PimdirMail)` and `pim_search_flags` behind `pim`, ungated from `client`; the primitives stay `pub(crate)` (0db0443)
- [x] io-pim: `PimSearchMatch` and `PimSearchMatchParams` removed, `PimSearchDay` on the three day variants (84edf94); no `hit` feature in io-pim
- [x] io-maildir, io-mbox: the filter evaluated in the coroutine (0629eea, 452c363)
- [x] io-imap, io-jmap, io-gmail, io-msgraph: read the day of `PimSearchDay` (cf8877b, df6d84d, 3a6e4eb, 695e2c8); io-pim-backends bounds follow (3e1ac5e)
- [x] Himalaya: `search` module and `SearchEmailsQuery::matches` removed, its pimdir backend evaluating with `pim_search_hit` (2f665f32); tests, 18 clippy sets, parities at baseline
- [x] Specs folded, logs written in every repository touched (2026-12-20)
