## MODIFIED Requirements

### Requirement: Structured definitions can be validated without an Engine

Compiler::validate SHALL check text or owned JSON definitions including static payloads and disabled rules with the same limits, functions and first error as Compiler::compile. Validation SHALL NOT consult or update a cache.

#### Scenario: A host validates an owned definition

- **WHEN** a caller validates a correct definition
- **THEN** no engine is required or returned

#### Scenario: A structured definition exceeds a limit

- **WHEN** a value exceeds the configured rule byte or compilation limit
- **THEN** validation returns the same resource error as owned-value compilation
