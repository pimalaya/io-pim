---
cairn: delta
change: bound-layers-end-to-end
---

## ADDED Requirements

### Secrets

- io-pim SHALL describe a secret as written as is or as a command whose first output line is the secret, and SHALL resolve it through `ProcessExec`.
- A secret SHALL never be printed by its `Debug` form.

## MODIFIED Requirements

### Bindings

- A binding SHALL list backends, each an id and a kind, in the application's order of preference, per domain request.
- Binding a backend whose kind no layer serves for that request SHALL fail before any I/O.
- A layer SHALL receive the id of its backend and SHALL ask the application for its configuration and sessions through its protocol's requests.
- A layer answering `Unsupported` SHALL pass the request to the next backend; any other result SHALL end the request.
- The future a layer returns SHALL be `Send`.

## REMOVED Requirements
