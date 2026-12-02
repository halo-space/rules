## ADDED Requirements

### Requirement: execution counters have a single owner

The rules crate SHALL define the public `Stats` type in a dedicated `stats`
module. Result models and runtime contexts MAY contain or update `Stats`, but
they SHALL NOT own its type definition.

#### Scenario: stats are returned with a decision

- **WHEN** a rule execution completes successfully
- **THEN** `Decision.stats` contains a `Stats` value
- **AND** the counters use the concise field names defined by the public
  contract

### Requirement: framework runs remain in memory

The rules and flow crates SHALL NOT own persistence for facts, messages,
workflow checkpoints, events, commands, or business data.

#### Scenario: a host runs a flow

- **WHEN** a component returns a message or a flow fails
- **THEN** the framework returns the value or typed error to the host
- **AND** it does not persist or deliver the value itself

### Requirement: boundary output is deterministic

The framework SHALL preserve caller metadata and deterministic ordering for
rule outputs, route emissions, completions, and execution counters.

#### Scenario: a host retries a run

- **WHEN** the host invokes the same plan with the same input and configuration
- **THEN** the framework produces the same ordered result or the same typed
  error
- **AND** idempotency and retry storage remain host responsibilities

### Requirement: Flow boundary values are transportable

`Message`, `Context`, `Route`, `Completion`, and `Output` SHALL provide stable
Serde representations. Deserializing a `Route` SHALL enforce the same label
invariant as constructing one in Rust.

#### Scenario: a Flow output crosses a process boundary

- **WHEN** a host serializes a completed `Output` and deserializes it later
- **THEN** the output, completions, messages, metadata, and route labels retain
  their values

#### Scenario: an invalid route is received

- **WHEN** a host deserializes a route with an empty or surrounding-whitespace
  label
- **THEN** deserialization fails before the route can enter a run

### Requirement: Flow counters have a single owner

The `flows` crate SHALL define its public `Stats` type in the dedicated
`stats` module. `Output` SHALL contain the value, and `Runner` SHALL update it
without duplicating counter state in the output model.

#### Scenario: a run completes with branches

- **WHEN** a Flow executes component steps, emits routes, and completes
  branches
- **THEN** `Output.stats` reports `steps`, `emits`, and `completions`
- **AND** the values are deterministic and match the returned completions
