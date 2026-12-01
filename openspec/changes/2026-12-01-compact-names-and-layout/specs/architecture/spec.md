# Architecture delta

## ADDED Requirements

### Requirement: approved compact names are used without aliases

The implementation SHALL use `policy`, `mode`, `rank`, `updates`, and the
approved compact statistics and Flow names. The old names SHALL not remain as
compatibility aliases.

#### Scenario: rule schema uses compact fields

- GIVEN a Rule IR document with `policy`, `rank`, and pattern `mode`
- WHEN the engine compiles the document
- THEN compilation succeeds
- AND the old `hitPolicy`, `salience`, and `cardinality` fields are rejected

#### Scenario: Flow uses namespaced controls

- GIVEN a Flow component implemented with `flow::Context` and `run::Options`
- WHEN the Flow crate is compiled
- THEN the component receives the namespaced execution context
- AND no `ExecutionContext` or `RunOptions` alias is exported

### Requirement: modules own one responsibility

The rules and Flow crates SHALL organize source files by module and feature,
using nested modules for related types and keeping each file focused on one
responsibility.

#### Scenario: schema and run controls are independently owned

- GIVEN code that needs a schema version or run controls
- WHEN it imports the type
- THEN it uses `schema::Version` or `run::Options`
- AND those types are implemented in their owning module files
