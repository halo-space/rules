# Exercise load and failure recovery in the host

## Why

Microbenchmarks and isolated regressions do not show how a queue, a slow
dependency or a rollback affects the requests the host actually completes.
A reproducible exercise needs both correctness checks and measured outcomes.

## What changes

- Add a separate load example to the existing host measurement project.
- Replay local numeric workload distributions against the public Rules and
  Flow APIs. Ship explicitly synthetic orders. Accept anonymized distributions
  without private identifiers, raw production payloads or remote access.
- Report latency, peak process RSS, queue pressure, rejection, recovery and
  simulated write integrity. Apply only operator-supplied performance limits.
- Leave production libraries, persistence, retry policies, routing and
  monitoring integrations in their current ownership boundaries.
