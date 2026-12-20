---
cairn: log
change: the-memo-in-the-backends
landed: 2026-12-20
---

# The resolved secrets in the backends' memo

Folds what 3a5838e "feat: share the resolved secrets across an account's backends" landed on 2026-12-19: the password a command resolved lives in the `PimMemo` of `PimBackends`, keyed by the command, lent to every call, and no longer in the endpoint; a refused password leaves the memo for every endpoint sharing it. Clearing the memo otherwise is the application's choice (Himalaya clears it after any failed command).

- Spec: session.md "An endpoint holds a backend's session and secret".
