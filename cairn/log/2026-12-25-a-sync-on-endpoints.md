---
cairn: log
change: a-sync-on-endpoints
landed: 2026-12-25
---

# The contract of a sync

`PimSync` (`heads`, `enumerate`, `fetch`), its `PimSyncLocal` variant, the `PimSyncBody` requests with their module `PimSyncBodies`, and `PimEndpointSync` on the endpoint. io-imap and io-webdav implement it, Neverest's IMAP and DAV run on it. The change stays active for the other backends, pacing, Android and Carillon. Also corrected: a session is bound to the state of its host (streams and buffers), not to one app value. Capabilities moved: sync (new), session.
