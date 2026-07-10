# Spec: Stack-Safe Composite Equality

## ADDED Requirements

### Requirement: composite equality does not recurse on the process stack

The expression evaluator SHALL compare nested arrays and objects with explicit
heap-backed traversal while preserving recursive equality semantics.

#### Scenario: deeply nested equal arrays

- GIVEN two programmatically constructed JSON arrays nested thousands of levels
- WHEN they are compared for equality
- THEN evaluation completes without process-stack exhaustion
- AND the result is true

### Requirement: iterative equality preserves short-circuit order

The stack-safe implementation SHALL preserve left-to-right array comparison,
object key-set checks, and strict nested type errors.

#### Scenario: earlier unequal value precedes an invalid type pair

- GIVEN corresponding arrays whose first values are unequal
- AND whose later values have incompatible JSON types
- WHEN they are compared for equality
- THEN the result is false without evaluating the later invalid pair
