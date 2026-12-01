## ADDED Requirements

### Requirement: reverse dependencies support exact removal

The incremental State SHALL own checked removal operations for evaluation and
frontier dependency links. Removing a record SHALL update its path-local
reverse links and aggregate live-state usage exactly once.

#### Scenario: dependent records are invalidated

- **GIVEN** a FactHandle appears in evaluation candidates, prefixes, or a
  stopped frontier
- **WHEN** the handle changes or is retracted
- **THEN** all dependent records are removed from their owning path
- **AND** unrelated path records remain unchanged

### Requirement: lifecycle record changes have an undo boundary

The State SHALL record each local derived-state mutation once and SHALL replay
the undo entries in reverse order when propagation fails.

#### Scenario: failed local propagation restores record usage

- **GIVEN** a path with existing evaluation, frontier, and dependency records
- **WHEN** local propagation fails after invalidation has started
- **THEN** the original record counts and aggregate usage are restored exactly
- **AND** a later snapshot sees the same state as before the mutation
