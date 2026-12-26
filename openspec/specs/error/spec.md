# error Specification

## Purpose
Define which layer supplies error context and how hosts read and transport rules and Flow diagnostics.
## Requirements
### Requirement: Errors have a stable serializable snapshot

Rules and Flow SHALL expose `Error::info()` returning an `error::Info` value
that serializes and deserializes with stable camel-case fields. Codes SHALL use
snake-case values. The rules snapshot SHALL preserve code, message, path,
ruleId and location. The Flow snapshot SHALL preserve code, message, node, step,
the nested rules source snapshot and join details.

#### Scenario: A rules error crosses a transport boundary

- **WHEN** a rules error is converted with `info()` and round-tripped through
  Serde
- **THEN** its code, message, ruleId, path and phase/location remain unchanged

#### Scenario: A Flow error preserves optional context

- **WHEN** a Flow error is converted with `info()` and round-tripped through
  Serde
- **THEN** node, step, source and join fields retain their presence and values

### Requirement: Error snapshots do not add retry behavior

`error::Info` SHALL contain diagnostic data only. It SHALL NOT retry work,
persist messages, generate idempotency keys or infer a host recovery policy.

#### Scenario: A component error is serialized

- **WHEN** a component returns `ComponentExecution`
- **THEN** its snapshot contains no fabricated source and the host decides
  whether a new attempt is safe

### Requirement: Error ownership and code access

Each Error and error::Info SHALL return its crate's copyable error::Code by value. A custom rule input SHALL be able to report its own source path. Only the engine SHALL attach phase and rule identity to a live rule error. Serialization, typed nested causes and separate source and limit paths SHALL be preserved.

#### Scenario: A host rejects invalid input

- **WHEN** an implementation of fact::Input rejects a field with an explicit path
- **THEN** the engine attributes the fact phase, preserves that path and does not assign a rule

#### Scenario: A rule fails inside a Flow node

- **WHEN** a consumer reads both live errors and both snapshots
- **THEN** the outer and nested code values agree with their respective snapshots without borrowing or cloning codes
