# api-surface Specification

## Purpose
Keep the published rules and Flow surface focused on reusable execution and
required extension contracts.
## Requirements
### Requirement: Engine is the single rules execution entry point

The rules crate SHALL expose compilation through `Engine` construction methods
and execution through `Engine` methods. It SHALL NOT expose free functions that
only construct an `Engine` and immediately call `execute`.

#### Scenario: Explicit limits remain available

- **WHEN** a caller needs non-default resource limits
- **THEN** the caller can use `Engine::from_json_with_limits` or
  `Engine::from_value_with_limits` before calling `execute`

### Requirement: Extension contracts remain public

The Flow crate SHALL keep public types required by external implementations,
including the component future type, node execution context, and built-in
registration kind.

#### Scenario: External component compiles

- **WHEN** a consumer implements `Component`
- **THEN** it can name `BoxFuture` and `flow::Context` in the trait method
  signature and register the built-in decision kind
