## ADDED Requirements

### Requirement: incremental internals do not imply a Rete network

The test-only stateful candidate SHALL use incremental, index, path, state, and
record terminology and SHALL NOT expose Network or Topology as current runtime
concepts.

#### Scenario: contributor inspects the stateful candidate

- **WHEN** its modules and types are read
- **THEN** the capability boundary is named `incremental`
- **AND** the Fact-type/path lookup owner has the local name `Index`

### Requirement: internal names remain contextual

Types and functions inside the incremental capability SHALL use concise local
names and SHALL NOT repeat the containing module role in every identifier.

#### Scenario: derived state is stored

- **WHEN** path-local evaluations, frontiers, Alpha results, and dependencies are owned
- **THEN** their container remains `Records`
- **AND** no `IncrementalRecords` or compatibility wrapper is introduced
