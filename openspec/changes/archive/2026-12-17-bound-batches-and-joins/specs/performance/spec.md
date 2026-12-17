## ADDED Requirements

### Requirement: Incremental evaluation gate

The project SHALL compare selected rule bindings and errors against scan after repeated mutations and measure cold and warm costs with the same match-only output. Public exposure SHALL require documented evidence and supported semantics.

#### Scenario: Evaluate the internal backend

- **WHEN** an order workload is replayed
- **THEN** the evaluation documents the workload, observed costs, correctness coverage and decision on public exposure
