## ADDED Requirements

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
