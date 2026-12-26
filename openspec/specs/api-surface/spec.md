# api-surface Specification

## Purpose
Keep the published rules and Flow surface focused on reusable execution and
required extension contracts.
## Requirements
### Requirement: Engine is the single rules execution entry point

The rules crate SHALL expose rule execution on Engine and configurable construction on Compiler. Engine::build SHALL delegate to default compilation. Free functions for one-shot execution SHALL NOT be exposed.

#### Scenario: Explicit limits remain available

- **WHEN** a caller needs non-default resource limits
- **THEN** Compiler::with_limits(limits) supplies them for validation and both compilation paths before Engine execution

### Requirement: Extension contracts remain public

The Flow crate SHALL keep public types required by external implementations,
including the component future type, node execution context, and built-in
registration kind.

#### Scenario: External component compiles

- **WHEN** a consumer implements `Component`
- **THEN** it can name `flow::BoxFuture` and `flow::Node` in the trait method
  signature and register the built-in decision kind

### Requirement: Public types have one import path

Error, Limits and Observer SHALL be available only at each crate root. Fact SHALL be available only at the rules root and Runner only at the Flow root. Rules SHALL expose observer::Collector, observer::Event and feature-gated observer::Tracing only in observer. The component future SHALL remain public as flow::BoxFuture. Removed names SHALL NOT be aliases.

#### Scenario: A host implements both observer protocols

- **WHEN** a consumer implements rules::Observer and flows::Observer and collects rule notifications
- **THEN** it uses rules::observer::Collector and names Flow calls through flows::observer::Call without importing internal modules

### Requirement: Read access follows the data owner

Flow nodes SHALL expose id(), step(), vars() and cooperative controls. Variable lookup and iteration SHALL be provided by Vars. Output SHALL expose the step count through stats().steps only.

#### Scenario: A component inspects its input

- **WHEN** a component receives a node and the host reads the completed output
- **THEN** node.id() returns the declared name, node.vars().get(name) reads the same per-item value and output.stats().steps equals the original logical step count
