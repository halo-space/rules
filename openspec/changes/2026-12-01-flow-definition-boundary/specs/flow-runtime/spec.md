## MODIFIED Requirements

### Requirement: plan and execution growth are bounded

Caller-controlled `Limits` SHALL bound the UTF-8 byte size of a Flow JSON
definition, graph nodes, graph edges, pending branches, executed steps, and
completed branches. The definition-byte check SHALL happen before JSON parsing
and component factory construction. Checks SHALL be overflow-safe and SHALL
return an error rather than truncate output.

#### Scenario: definition is one byte over its limit

- **WHEN** compilation receives a JSON definition whose UTF-8 byte length is
  greater than `max_definition_bytes`
- **THEN** compilation fails with a resource-limit error
- **AND** no component factory executes

#### Scenario: definition is exactly at its byte limit

- **WHEN** compilation receives a JSON definition whose UTF-8 byte length equals
  `max_definition_bytes`
- **THEN** byte validation succeeds and normal JSON and graph validation follows

### Requirement: Flow JSON object keys are unique

Flow compilation SHALL reject a JSON object that repeats an object key at any
nested level, including component configuration. The rejection SHALL use the
`InvalidJson` error code and SHALL happen before component factories execute.

#### Scenario: a top-level key is repeated

- **WHEN** a Flow definition contains the same top-level key more than once
- **THEN** compilation fails with `InvalidJson`

#### Scenario: a nested configuration key is repeated

- **WHEN** a component configuration object contains the same key more than
  once
- **THEN** compilation fails with `InvalidJson`
- **AND** no component factory executes
