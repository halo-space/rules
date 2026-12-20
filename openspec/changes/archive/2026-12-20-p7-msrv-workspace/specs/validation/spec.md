# Validation

## ADDED Requirements

### Requirement: Minimum Rust covers the workspace

CI SHALL run all workspace targets with all features on the highest declared
minimum Rust version after the independent consumer checks.

#### Scenario: Internal code regresses on MSRV

- **WHEN** a test, example, benchmark, or library target no longer compiles or
  passes on the declared minimum Rust version
- **THEN** the minimum-version CI job fails before the change can merge
