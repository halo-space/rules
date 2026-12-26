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

### Requirement: Definition errors retain their original field paths

For the same normalized definition, text and owned JSON inputs SHALL report
the same source path. Paths SHALL use the JSON field names, zero-based array
indexes and JSON-quoted brackets for keys that would be ambiguous. Errors
without a more specific JSON location SHALL use `$` for the document root.

#### Scenario: A typed rule or nested action field fails

- **WHEN** a rule contains an invalid rank, a malformed pattern or a missing required action field
- **THEN** the rules error and its snapshot SHALL retain the original field path and compile location, including the original indexes of disabled rules

#### Scenario: A Flow definition fails

- **WHEN** a definition has an invalid node, edge, join source or registration
- **THEN** both `Error::path()` and `error::Info::path()` SHALL identify the failing field or element without inventing an execution step
- **AND** the Flow snapshot SHALL preserve that path through JSON serialization and deserialization

#### Scenario: A decision node contains a malformed rule

- **WHEN** a rule inside a decision configuration fails compilation at `rules[0].rank`
- **THEN** the Flow path SHALL include the node index, `config.rules` and that rule path
- **AND** the original rule source SHALL keep its own relative path and phase

#### Scenario: A failure has no definition field

- **WHEN** a component fails during execution
- **THEN** Flow SHALL preserve node, step and any typed cause without assigning a definition path or changing the execution snapshot shape

#### Scenario: Several action fields are invalid

- **WHEN** a tagged action has more than one invalid field
- **THEN** tag selection SHALL preserve normalized field order so all supported JSON feature combinations report the same first field

#### Scenario: A collection count exceeds its compile limit

- **WHEN** a rule or Flow array exceeds a configured item count
- **THEN** the source path SHALL identify the first excess item in declaration order while preserving the original resource limit diagnostic

### Requirement: Decision input paths survive transport

Flow SHALL use its existing optional `path` for a failure located in the
current decision input. `Error::path()`, `error::Info::path()` and the JSON
snapshot SHALL preserve the same `payload`-rooted path, node and one-based
step. Runtime input paths SHALL be distinct from graph definition paths.
The host SHALL NOT need to parse diagnostic text to recover a position.

#### Scenario: Decision input crosses a process boundary

- **WHEN** a missing field in the second Fact is reported at a downstream decision node
- **THEN** serializing and deserializing the Flow snapshot preserves `payload[1].id`, the executing node and its step with no rule cause

#### Scenario: The engine rejects a fact

- **WHEN** a rule input error identifies `facts[1].data` or `facts[1].id`
- **THEN** Flow returns ComponentExecution with the corresponding `payload[1].data` or `payload[1].id` path
- **AND** the typed rule cause and nested snapshot preserve the original code, path and phase

#### Scenario: The fact budget is exceeded

- **WHEN** the engine receives more facts than allowed
- **THEN** the rule input path SHALL identify the first excess fact while the limit location retains the name `facts`
- **AND** a decision node SHALL project this index to its own payload path without changing the limit cause

#### Scenario: An error has no input location

- **WHEN** a rule condition or action fails without an input path
- **THEN** the Flow snapshot omits `path` and preserves the nested rule diagnostic
