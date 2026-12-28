## ADDED Requirements

### Requirement: Inspect a Flow without constructing components

The runtime SHALL support static inspection of text and structured definitions with default or explicit compile limits. Inspection SHALL share JSON admission, schema, topology, join and explicit exit validation with runner construction. It SHALL NOT invoke a factory, a user handler, an embedded rule compiler or a host function.

#### Scenario: Edit without a registry

- **WHEN** a valid graph is inspected without a registry
- **THEN** each node is marked unchecked and declared edges, joins and explicit exits remain visible
- **AND** structural errors, input limits and their locations match construction

#### Scenario: Resolve all registrations first

- **WHEN** a registry is supplied
- **THEN** structural errors precede registration errors and every kind is resolved before checking any bound node
- **AND** a missing kind reports the same node and field as construction

#### Scenario: Verify a fixed handler and defer a factory

- **WHEN** all kinds resolve
- **THEN** inspection checks bound handlers in node order with construction's configuration, route and strict coverage rules
- **AND** a factory is marked deferred even when registered as a decision component
- **AND** normal construction retains its original interleaved factory and route error order

### Requirement: Ordered Flow preview

Inspection SHALL return a serializable graph containing its identity, entry, strictness, nodes and edges in source order. Each node SHALL expose its identity, kind, join order, explicit exits and verification status. The preview SHALL omit configuration and execution data.

#### Scenario: Distinguish known exits from unknown declarations

- **WHEN** a checked handler has connected and untargeted routes
- **THEN** its declared routes and all untargeted routes are shown in handler order, including implicit exits
- **AND** a checked terminal has empty declarations while unchecked and deferred nodes have no inferred declarations
- **AND** fan-out edges and join sources retain their respective declared order
