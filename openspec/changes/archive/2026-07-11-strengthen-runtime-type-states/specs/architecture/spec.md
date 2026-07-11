# Spec: Runtime Type States

## ADDED Requirements

### Requirement: domain modes use explicit types

Internal functions SHALL represent mutually exclusive domain modes with enums
instead of boolean arguments whose values require caller-side interpretation.

#### Scenario: quantified matcher call

- GIVEN matcher code selecting `exists` or `not` behavior
- WHEN it calls a quantified matching function
- THEN the mode is represented by an exhaustively matched enum
- AND no boolean argument encodes the quantifier meaning

### Requirement: correlated runtime state has one type owner

Fields that are valid only in correlated combinations SHALL be grouped into an
enum whose variants each represent one valid runtime state.

#### Scenario: Join lookup readiness

- GIVEN an execution-local Join lookup
- WHEN it has no candidates
- THEN it is represented by an explicit empty state
- AND when it is ready, its key shape and buckets coexist in the same state

### Requirement: independent absence remains optional

The implementation SHALL retain `Option` when absence is itself a valid state
independent of neighboring fields.

#### Scenario: lookup optimization unavailable

- GIVEN candidate values that cannot form a semantically safe lookup
- WHEN lookup construction is attempted
- THEN absence selects the existing ordered-scan fallback
- AND that valid fallback is not conflated with an invalid type state

### Requirement: Rust guidelines define type-state modeling

Project Rust guidelines SHALL require invalid states to be made
unrepresentable, while documenting that booleans and `Option` remain valid for
independent binary values and optional data.

#### Scenario: contributor models related fields

- GIVEN a contributor adds fields whose legal values depend on one another
- WHEN the internal Rust type is designed
- THEN the contributor considers an enum or dedicated type
- AND adds exhaustive matching and focused state-transition tests where needed
