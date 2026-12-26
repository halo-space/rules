## ADDED Requirements

### Requirement: Resolve all node factories before construction

For text and owned JSON definitions, the compiler SHALL validate graph
structure, compile limits and joins before resolving component kinds.
It SHALL resolve all node registrations before invoking any factory.

#### Scenario: More than one kind is missing

- **WHEN** a valid graph references unregistered kinds after a registered node
- **THEN** compilation SHALL return `UnknownComponent` at the first missing node in declaration order, without a step or any factory call, even if an earlier factory or route would fail

#### Scenario: Invalid graph also references a missing kind

- **WHEN** a graph or limit check fails and a node kind is unregistered
- **THEN** the graph or limit error SHALL take precedence and no factory SHALL run

#### Scenario: Multiple nodes use the same kind

- **WHEN** all kinds resolve and all nodes are valid
- **THEN** the compiler SHALL invoke the corresponding factory once per node with its own configuration in node declaration order, independent of entry and edge order
- **AND** the runner SHALL reuse those components without consulting the registry

#### Scenario: Configuration or component routes are invalid

- **WHEN** all kinds resolve but a factory or its declared route validation fails
- **THEN** compilation SHALL preserve the error at that node and SHALL NOT invoke factories for later nodes
