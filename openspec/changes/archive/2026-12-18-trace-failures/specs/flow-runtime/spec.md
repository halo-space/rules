## ADDED Requirements

### Requirement: Join input diagnostics

A duplicate or metadata mismatch SHALL identify the join target and the input node with its logical step. A partial join SHALL list missing sources in declared order without a fabricated step.

#### Scenario: Bad second input

- **WHEN** a message conflicts with earlier metadata
- **THEN** the error identifies the receiving join and separately the source of the conflicting input

### Requirement: Optional run observation

Flow SHALL support opt-in synchronous observation of actual starts and finishes, successfully dispatched emissions in FIFO order and the final run error. Batch events SHALL identify the input index. Observation SHALL NOT change scheduling or budgets.

#### Scenario: Later branch finishes first

- **WHEN** two admitted components return in reverse order
- **THEN** finishes reflect actual completion and dispatched routes still follow logical step order

### Requirement: Flow explanation

A single explained Flow SHALL record only started invocations, at most max_steps, in logical order. Failure SHALL carry the original error and reached steps without any partial output.

#### Scenario: Admission rejected

- **WHEN** cancellation or a limit prevents a component call
- **THEN** the error is preserved and no invocation is recorded for that component
