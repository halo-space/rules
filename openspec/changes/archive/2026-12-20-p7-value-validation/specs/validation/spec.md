# Validation

## ADDED Requirements

### Requirement: Structured definitions can be validated without an Engine

The rules crate SHALL provide validation-only methods for owned JSON values on
`Compiler` and `Engine`. They SHALL use the same compilation limits and first
error as the corresponding `compile_value` and `from_value` methods.

#### Scenario: A host validates an owned definition

- **WHEN** a caller invokes `Compiler::validate_value` or
  `Engine::validate_value`
- **THEN** the definition is checked and no execution engine is required

#### Scenario: A structured definition exceeds a limit

- **WHEN** a value exceeds the configured rule byte or compilation limit
- **THEN** validation returns the same resource error as owned-value compilation
