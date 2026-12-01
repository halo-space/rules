## ADDED Requirements

### Requirement: Flow execution honors deadline and cancellation controls

The Runner MUST check the configured deadline and cancellation token at node
execution boundaries and MUST stop dispatching later work after a control
failure.

#### Scenario: cancelled execution stops before the entry node

- **GIVEN** a cancellation token that is already cancelled
- **WHEN** the Runner starts a message
- **THEN** it returns `Cancelled`
- **AND** no component executes

#### Scenario: deadline stops queued branches

- **GIVEN** a deadline that has elapsed after a component completes
- **WHEN** the Runner would dispatch another node
- **THEN** it returns `DeadlineExceeded`
- **AND** no later node executes

#### Scenario: existing run APIs remain deterministic

- **GIVEN** a caller uses `run` or `run_with`
- **WHEN** no explicit control options are supplied
- **THEN** the Runner behaves as before with no deadline or cancellation
