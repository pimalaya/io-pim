---
cairn: spec
capability: secret
status: current
---

# Secrets

The credentials a binding asks of its host when it opens a session, and the refusals it tells the host of.

### Requirement: The secret of the configuration

The endpoint SHALL take its secret as pimalaya-config's `Secret` (raw, or a command run through io-process, its first line kept), so that an application hands its configuration over as it reads it; a command failing SHALL fail the call coded `Secret` with pimalaya-config's text.

#### Scenario: A command secret
- GIVEN the secret `pass show mail`
- WHEN the endpoint opens its session
- THEN the host runs the command and the session opens with the first line it printed
