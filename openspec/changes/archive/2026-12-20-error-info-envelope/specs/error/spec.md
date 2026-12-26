## ADDED Requirements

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
