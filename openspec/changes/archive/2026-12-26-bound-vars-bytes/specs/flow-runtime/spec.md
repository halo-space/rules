## ADDED Requirements

### Requirement: Flow variable byte admission

Flow SHALL check the complete map byte budget after message reservation
and all variable depth checks and before cancellation, deadline, step checks
or callbacks. Execution and lazy batch preflight SHALL use the same check.
A batch SHALL admit each pulled input before pulling the next, retaining
only an error for a rejected slot. Accepted inputs and rejection results
SHALL respect the existing ordered window and item isolation.

#### Scenario: Oversized variable map

- **WHEN** the compact map is one byte over the limit
- **THEN** admission returns ResourceLimitExceeded for `variable bytes` at the entry node and step one without exposing variable keys or values
- **AND** no component starts, explanation has no steps and an execution observer receives one error with the applicable item index

#### Scenario: Competing input errors

- **WHEN** a map exceeds both depth and byte limits
- **THEN** variable depth wins, subject to earlier width and message errors

#### Scenario: Lazy batch with invalid inputs

- **WHEN** a requested window includes oversized maps followed by valid inputs
- **THEN** the runner drops each rejected input before requesting another, yields results in input order and runs valid items independently
- **AND** preflight pulls only one item per request and starts no components
