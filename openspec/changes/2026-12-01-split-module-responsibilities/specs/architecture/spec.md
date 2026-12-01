## ADDED Requirements

### Requirement: module boundaries have single responsibilities

The Rust implementation MUST organize compiler, engine, matcher, and runtime
context code by distinct responsibilities. Root module files MUST provide
module declarations and narrow re-exports, while implementation details live
under the corresponding module directory.

#### Scenario: compiler responsibilities are separated

- **GIVEN** the compiler module is inspected
- **WHEN** JSON parsing, plan compilation, and validation code are located
- **THEN** the module boundary delegates those responsibilities to focused
  implementation files

#### Scenario: engine responsibilities are separated

- **GIVEN** the engine module is inspected
- **WHEN** construction, execution, and fact conversion code are located
- **THEN** each responsibility has a focused implementation module

#### Scenario: runtime responsibilities are separated

- **GIVEN** the runtime matcher and context modules are inspected
- **WHEN** matching, payload evaluation, and execution state code are located
- **THEN** each responsibility has a focused implementation module

### Requirement: behavior and names remain stable

The refactor MUST preserve the approved public names, serialized field names,
error behavior, ordering, limits, and execution results. It MUST NOT add
compatibility aliases or duplicate implementations.

#### Scenario: existing execution contract is preserved

- **GIVEN** valid and invalid inputs covered by the existing tests
- **WHEN** the refactored modules compile and execute them
- **THEN** the same results, errors, serialized names, and limit boundaries are
  observed
