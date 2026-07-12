## ADDED Requirements

### Requirement: JSON graphs compile before execution

The runtime SHALL compile a JSON definition with an explicit entry, nodes, and
labelled edges into an immutable reusable `Plan` before any component executes.

#### Scenario: valid graph compiles

- **WHEN** every node ID is unique, the entry exists, references resolve, every
  node is reachable, and the graph is acyclic
- **THEN** compilation returns a reusable `Plan`

#### Scenario: invalid graph is rejected

- **WHEN** a graph has a duplicate ID, missing entry or target, unreachable
  node, self-edge, or cycle
- **THEN** compilation returns a typed error
- **AND** no component executes

### Requirement: component configuration is compiled by a factory

Each node kind SHALL resolve through a caller-owned `Registry`, and its
`Factory` SHALL validate raw JSON configuration and construct a component
before the plan is returned.

#### Scenario: component kind is unknown

- **WHEN** a node references a kind absent from the registry
- **THEN** compilation fails with the node ID and kind

#### Scenario: component configuration is invalid

- **WHEN** a registered factory rejects a node configuration
- **THEN** compilation fails with the node ID
- **AND** runtime scheduling does not begin

### Requirement: registered kinds are unambiguous

`Registry` SHALL reject an empty kind and duplicate registration and SHALL not
use global mutable registration.

#### Scenario: duplicate kind is registered

- **WHEN** a caller registers the same kind twice in one registry
- **THEN** the second registration returns an error
- **AND** the first factory remains registered

### Requirement: components return explicit outcomes

A component SHALL return an executor-neutral future resolving to either one or
more ordered route emissions or explicit branch completion. Components SHALL
NOT call downstream nodes or scheduler continuation methods.

#### Scenario: component emits routes

- **WHEN** a component completes with ordered emissions
- **THEN** the scheduler owns all downstream lookup and execution
- **AND** emission order is preserved

#### Scenario: component returns no emissions

- **WHEN** a component produces an empty emission collection
- **THEN** execution fails instead of implicitly completing or hanging

### Requirement: routes are declared and validated

Each component SHALL declare the routes it may emit. Compilation SHALL reject
an edge unsupported by its source component, and execution SHALL reject an
undeclared emitted route.

#### Scenario: edge route is unsupported

- **WHEN** a definition connects a source through a route it did not declare
- **THEN** compilation fails before any run starts

#### Scenario: component violates its declaration

- **WHEN** a component emits a route absent from its declaration
- **THEN** the run fails with the current node ID and route

### Requirement: routing is deterministic and ordered

M10.1 SHALL execute pending nodes sequentially through a FIFO queue. Emissions
and same-route outgoing edges SHALL retain definition order.

#### Scenario: one emission fans out

- **WHEN** one emitted route matches multiple outgoing edges
- **THEN** every target receives an owned message
- **AND** targets execute in edge definition order

#### Scenario: route has no target

- **WHEN** a declared emitted route has no matching outgoing edge
- **THEN** the branch completes with its source node, route, and message

### Requirement: runs are isolated

Every `Runner` invocation SHALL create independent pending work, counters,
completions, and `Context`; a reusable plan SHALL NOT retain messages or
run-local variables between invocations.

#### Scenario: the same plan runs twice

- **WHEN** two runs use different messages and context variables
- **THEN** each output contains only its own branch results
- **AND** neither run observes the other's variables

### Requirement: plan and execution growth are bounded

Caller-controlled `Limits` SHALL bound graph nodes, graph edges, pending
branches, executed steps, and completed branches. Checks SHALL be overflow-safe
and SHALL return an error rather than truncate output.

#### Scenario: graph is one node over its limit

- **WHEN** compilation receives one more node than allowed
- **THEN** compilation fails before factories execute

#### Scenario: fan-out exceeds pending work

- **WHEN** scheduling an emission would exceed the pending branch limit
- **THEN** the run returns a resource-limit error
- **AND** no partial `Output` is returned

### Requirement: decision components invoke the rules engine

The built-in `decision` factory SHALL compile inline Rule IR into a
`rules::Engine`, require an input payload representing `Vec<rules::Fact>`, and
replace the outgoing payload with serialized `rules::Output`.

#### Scenario: at least one rule matches

- **WHEN** a decision component executes Facts that produce a non-empty matched
  collection
- **THEN** it emits the `matched` route with the serialized rule output

#### Scenario: no rule matches

- **WHEN** a decision component executes valid Facts with no matches
- **THEN** it emits the `unmatched` route with the serialized rule output

#### Scenario: decision input is invalid

- **WHEN** the message payload cannot deserialize as a Fact array
- **THEN** execution fails with the decision node ID
- **AND** no downstream component executes

### Requirement: deferred workflow features remain absent

M10.1 SHALL NOT add concurrent branch scheduling, implicit branch aggregation,
cycles, retries, persistence, dynamic plugins, AOP, hot reload, nested plans, or
protocol-specific components.

#### Scenario: converging edges are defined

- **WHEN** two branches target the same ordinary node
- **THEN** the node executes once per arriving message
- **AND** the runtime does not implicitly aggregate those messages
