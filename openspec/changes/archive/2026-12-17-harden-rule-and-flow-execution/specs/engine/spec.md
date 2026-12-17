## ADDED Requirements

### Requirement: bindings count all materialized pattern outputs

Stats SHALL sum each reached pattern's output length across rules before policy selection.

#### Scenario: a later pattern eliminates all bindings

- **WHEN** two bindings reach the second pattern and none survive
- **THEN** bindings is two and hits is zero

### Requirement: source errors carry original locations

Compilation, Fact validation, match, var and action failures SHALL identify their phase and source path when available. Flow decision errors SHALL preserve the typed rule cause.

#### Scenario: filtered rule precedes failing rule

- **WHEN** a disabled rule precedes an invalid condition
- **THEN** the path uses the original rule and pattern indices
