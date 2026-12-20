# Validation

## ADDED Requirements

### Requirement: Published packages pass the consumer contract

Release CI SHALL run the consumer integration tests in a temporary project that
uses exact crates.io versions of both published packages and no path patches.

#### Scenario: A published API or wire field regresses

- **WHEN** the public surface, serialized decision fields, or Flow error chain
  no longer matches the consumer tests
- **THEN** the registry contract job fails independently of workspace path
  dependencies
