## ADDED Requirements

### Requirement: Local pure functions

A caller-owned compiler SHALL bind named pure callbacks with fixed arity. Only valid identifier paths SHALL be accepted. Duplicate and built-in names SHALL be rejected without replacement. Functions SHALL be resolved at compilation and remain isolated from other compilers and the default cache.

#### Scenario: Unknown or mismatched function

- **WHEN** an expression uses an unregistered name or wrong argument count
- **THEN** compilation fails with ExpressionParse at the expression source

#### Scenario: A callback fails

- **WHEN** a registered function returns an error
- **THEN** evaluation returns ExpressionEvaluation with the function name and source context

#### Scenario: Skipped expression

- **WHEN** a callback occurs only in an untaken branch or unused var
- **THEN** it is neither invoked nor charged
