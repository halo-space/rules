## MODIFIED Requirements

### Requirement: lifecycle benchmarks identify incremental scenarios

Criterion lifecycle scenarios SHALL use `incremental` identifiers for the
stateful candidate and SHALL use the hidden `Lifecycle` harness without exposing
its internal paths or records.

#### Scenario: lifecycle benchmark runs

- **WHEN** cold, mutation, unrelated-Fact, unrelated-path, or checkpoint scenarios run
- **THEN** benchmark reports use incremental terminology
- **AND** the measured operations and timing boundaries remain unchanged
