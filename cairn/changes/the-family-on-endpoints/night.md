# Night of 2026-12-20

Owner's order: start alone once the two other sessions (Himalaya's review of 2026-12-20, the server's) have finished.

## Start check

- Both idle notices received, and Himalaya's night.md shows step 6 done (its unsigned commits written); else wait for the next idle.
- No `cargo` or `rustc` of another session running.
- The server session's tree: if it holds uncommitted work in crates/ or in the workspace manifest, the server stream does not start tonight.

## Streams

1. **R6 and C5 (Claude, read-only, no build).** How Himalaya runs its sessions after tonight's review (`Kept<C>`, one `PimMemo` on `Session`), how that carries to watch and sync; where a search matcher lives without io-pimdir, for cards and mail alike. Written to r6-c5.md beside this file, for the owner on 2026-12-21.
2. **Carillon (agent, real repository, uncommitted).** Relock on the pushed `coroutine-v2` heads, the io-maildir break fixed (`TimeWall`, `EnvPidGet`, `EnvHostnameGet`, the time module in every build), then step 2: the mail backends (imap, jmap, gmail, msgraph, maildir) on `PimEndpoint` sessions, the bindings' `*PimConfig`, the arrival summary as the envelope capability. Feeds R6.
3. **contacts-and-calendars (agent, lane copy).** io-pim copied after tonight's commits into ~/code/pimalaya/.lanes/contacts-and-calendars; `collection`, `contact`, then `calendar`, codes, macro list, `pim_unserved!`, unit tests by hand. The real io-pim is not touched before the owner re-signs and pushes in the morning.
4. **Ortie (agent or Claude, real repository, uncommitted).** Relock, tests, clippy.
5. **Server steps 1 to 3 (agent, lane copy), only if the start check allows it.** The tokio catalogue, LMTP and submission on io-smtp's server session, the relay on io-smtp's client; tests against a local PostgreSQL. Last in the build queue.

Not tonight: the relocks of Neverest and Android (they would be redone after the morning push), anything in io-pim, the bindings or Himalaya's real trees, any live account.

## Rules

- No git write (no grant in this session): everything stays in working trees and lanes.
- One build at a time on the machine: every build through `flock` on one lock file, `nice -n 19`, `CARGO_BUILD_JOBS=2`.
- Before every build: `df -h /tmp /`; below 15 GB on /tmp or 50 GB on /, `cargo clean` a target already done with, never a source tree.
- A stream whose gate stays red with no simple fix stops; the reason is written below.

## Journal
