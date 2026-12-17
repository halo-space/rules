## ADDED Requirements

### Requirement: indexed routes and explicit exits

The compiler SHALL index each node's declared routes and retain target order. A missing route declaration SHALL remain an error. With strict enabled every declared route SHALL have targets or be named in the node's unhandled list. The compiler SHALL reject duplicate, unknown or connected entries in that list. Strict defaults to false.

#### Scenario: intentional exit

- **WHEN** a component emits a declared route listed as unhandled without a target
- **THEN** the branch produces an Unhandled completion, distinct from explicit Complete

#### Scenario: missing connection

- **WHEN** strict is true and a declared route has neither a target nor an explicit exit
- **THEN** plan construction fails with the source node and route

#### Scenario: default mode

- **WHEN** strict is absent and a declared route has no target
- **THEN** emitting it still produces an Unhandled completion

#### Scenario: interleaved routes

- **WHEN** several edges for a route are interleaved with other routes
- **THEN** dispatch selects only the requested route in definition order
