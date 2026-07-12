## ADDED Requirements

### Requirement: lifecycle concerns have separate module owners

The internal Network SHALL keep State storage, lifecycle transactions,
propagation traversal, reverse dependencies, snapshot materialization, and
resource accounting in modules with one primary responsibility.

#### Scenario: lifecycle rollback changes

- **WHEN** a contributor changes update rollback behavior
- **THEN** the lifecycle transaction is owned by the mutation module
- **AND** ordered candidate traversal and snapshot policy do not move into that file

### Requirement: derived state is replaceable by rule path

Network derived records SHALL retain rule-path identity so a lifecycle operation
can move and replace affected paths without clearing unrelated paths.

#### Scenario: unrelated rules share one State

- **WHEN** an order changes and another rule references only devices
- **THEN** the device rule's evaluation, frontier, Alpha, and dependency records remain present
- **AND** only paths containing the order Fact type are rebuilt

### Requirement: whole-State checkpoints are removed

Lifecycle operations SHALL use explicit Memory undo data and moved affected
derived records and SHALL NOT clone the complete State as a transaction strategy.

#### Scenario: an update exceeds a limit

- **WHEN** affected-path recomputation fails after tentative Memory update
- **THEN** the prior Fact, revision, identities, and derived records are restored exactly
- **AND** unrelated path records were never copied or removed
