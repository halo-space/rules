## ADDED Requirements

### Requirement: graph edges are unique

Compilation SHALL reject duplicate source, route and target triples before factories run.

#### Scenario: legal fan-out

- **WHEN** a source route points to two distinct targets
- **THEN** both execute in edge order

### Requirement: retained message bytes are bounded

Flow SHALL enforce max_buffer_bytes on the sum of serialized queued and completed messages including metadata, charging all targets before cloning and releasing queued bytes at dequeue.

#### Scenario: combined messages exceed the limit

- **WHEN** individually valid messages exceed the aggregate budget
- **THEN** the run fails with a contextual resource limit error before retaining those messages
