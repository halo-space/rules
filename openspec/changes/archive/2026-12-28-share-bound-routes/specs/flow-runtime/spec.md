## ADDED Requirements

### Requirement: Shared fixed route declarations

A graph build or registered preview SHALL reuse a bound handler's route lookup across its nodes. A plan SHALL keep wiring specific to each node and SHALL NOT require the registry during execution.

#### Scenario: A shared declaration has different connections

- **WHEN** multiple nodes use the same fixed handler and have different outgoing edges
- **THEN** each node dispatches only its own targets in edge order and a declared but unwired label remains an unhandled exit
- **AND** previews retain handler order for declarations and exits, while undeclared emissions still fail at the emitting node and step

#### Scenario: Shared storage does not change diagnostic precedence

- **WHEN** a bound handler has invalid configuration, duplicate declarations, invalid wiring or missing strict coverage
- **THEN** preview and construction retain the first applicable diagnostic in the original order with its source node and field
- **AND** duplicate labels remain a graph-time error and explicit unhandled errors precede the first missing route in declaration order

#### Scenario: Factory routes are not fixed by kind

- **WHEN** a factory is used by multiple nodes
- **THEN** construction validates each component's own routes before calling the next factory in declaration order
- **AND** inspection defers the factory without calling it
