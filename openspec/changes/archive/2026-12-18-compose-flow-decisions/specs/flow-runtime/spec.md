## ADDED Requirements

### Requirement: Context per batch item

An ordered batch SHALL support an immutable business context per message. Each item SHALL see only its own context and yield results in input order with the same controls, independent budgets and errors as an individual serial run.

#### Scenario: Interleaved tenants

- **WHEN** two tenant contexts alternate and a later item finishes first or fails
- **THEN** the stream preserves input order and context isolation, including after failure

### Requirement: Explicit decision output

A decision node SHALL accept a Fact array and select either a full decision by default or the final Fact array through an explicit facts output. Both outputs SHALL preserve metadata and the matched or unmatched route. Invalid selections SHALL fail graph construction.

#### Scenario: Three consecutive decisions

- **WHEN** validation and risk nodes emit facts to a discount node
- **THEN** the final node sees earlier assignments and the original metadata

#### Scenario: Projected decision exceeds a rule budget

- **WHEN** a full decision exceeds its rule output budget but only facts are requested
- **THEN** execution fails before projection and retains the rule cause

### Requirement: Host-configured decisions

A registered decision factory SHALL compile each node with its own configured compiler, isolate plans across registries and create an optional rule observer per invocation from the current context. Rule errors SHALL retain their typed causes and flow locations.

#### Scenario: Different implementations of one function

- **WHEN** two registries compile the same rule text with different functions of the same name
- **THEN** each graph executes its own implementation and configured limits

#### Scenario: Concurrent observation

- **WHEN** a reusable node is executed in a batch
- **THEN** each item receives independent observer state for its own context

### Requirement: Structured flow definitions

A plan SHALL accept an owned JSON graph, enforce its compact definition byte limit before invoking factories and use the same graph validation, configuration and error paths as the compact text form.

#### Scenario: Oversized graph

- **WHEN** a structured definition exceeds the limit
- **THEN** no component is built and a resource limit error is returned
