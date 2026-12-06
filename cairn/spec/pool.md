---
cairn: spec
capability: pool
status: current
---

# Pools

Instances of a backend handed out to the jobs of an application, one session or many, and what a host owes the instances it runs.

### Requirement: One pool for one or many

`PimPool` SHALL give a single instance per take until one was put back warm, then at most its maximum per take, idle ones first, and SHALL keep at most its maximum idle, giving back to the host the instances it does not keep. It does not count the instances taken and not yet put back: two takes before a put may hand out more than the maximum together.

#### Scenario: First authentication failing
- GIVEN a pool of maximum four, no instance warm, a wrong password
- WHEN a batch of ten jobs takes its instances
- THEN one instance tries and fails, and no other authenticates

### Requirement: A host forgets a closed handle

A host SHALL remove a handle's read buffer when it answers its `NetClose`, and SHALL run an instance's requests on the host that opened its handles.

#### Scenario: Three instances on three threads
- GIVEN three hosted instances on three threads pulling one queue
- WHEN each sends its messages
- THEN every message leaves once, each on its own instance's session
