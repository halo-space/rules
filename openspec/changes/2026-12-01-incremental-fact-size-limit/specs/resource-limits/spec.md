## ADDED Requirements

### Requirement: incremental facts obey the data byte limit

Incremental state loading, insertion, and update MUST reject a Fact whose
serialized `data` value exceeds `Limits.max_fact_bytes`.

The rejection MUST occur before the Fact enters Memory or mutation checkpoints
are changed.

#### Scenario: oversized incremental insert is rejected

- **GIVEN** a valid incremental state and a Fact larger than the configured
  byte limit
- **WHEN** the Fact is inserted
- **THEN** the operation returns a resource limit error and the state remains
  unchanged

#### Scenario: oversized incremental update preserves the previous Fact

- **GIVEN** a loaded Fact and an oversized replacement with the same identity
- **WHEN** the replacement is updated
- **THEN** the operation returns a resource limit error and the previous Fact
  remains active
