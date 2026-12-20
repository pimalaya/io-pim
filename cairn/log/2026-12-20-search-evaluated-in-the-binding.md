---
cairn: log
change: search-evaluated-in-the-binding
landed: 2026-12-20
---

# Search evaluated in the binding

io-pim drops `PimSearchMatch` and `PimSearchMatchParams`: no binding asks the host whether a message is a hit, and no application keeps a query beside the run. Maildir, mbox and pimdir evaluate `PimSearch::filter` themselves with io-pimdir's `pim_search_hit` (feature `pim`, ungated from `client`, so Maildir and mbox pull no SQLite). The day variants of `PimSearchFilter` (`Date`, `AfterDate`, `BeforeDate`) hold a `PimSearchDay` instead of a `NaiveDate`: the day the servers translate, and its span `[start, end)` in Unix seconds in the user's zone, which `pim_search_hit` compares, so Maildir and mbox keep v3's days in the user's zone. The walk lives in io-pimdir, not behind a `hit` feature of io-pim as first proposed; no `AttachmentText` variant was needed (open point 2).

Commits: io-pim 84edf94; downstream io-pimdir 0db0443, io-maildir 0629eea, io-mbox 452c363, io-pim-backends 3e1ac5e, io-imap cf8877b, io-jmap df6d84d, io-gmail 3a6e4eb, io-msgraph 695e2c8, Himalaya 2f665f32. All local, unsigned, path patches, not pushed. Plan and gates in io-pimdir's cairn, changes/the-store-on-io-free (night.md, journal.md).

Gate: unit tests and clippy of every crate touched; Himalaya's tests and 18 clippy sets; the v3 parity at baseline (local 1450 of 1456, HTTP 328 of 332, Stalwart JMAP 575 of 575, IMAP at 688 of 697 once the SMTP greeting failures were rerun 3 s apart).

Capabilities moved: mail ("A search day carries its bounds" and "The filter evaluated by the binding" added).
