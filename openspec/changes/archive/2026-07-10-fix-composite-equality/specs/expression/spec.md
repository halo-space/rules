# Spec: Recursive Composite Equality

## ADDED Requirements

### Requirement: composite equality preserves numeric semantics recursively

The expression evaluator SHALL compare numeric values inside arrays and objects
with the same exact numeric semantics used by top-level equality.

#### Scenario: integer and float inside an array

- GIVEN one array containing JSON integer `1`
- AND another array containing JSON float `1.0`
- WHEN the arrays are compared with `==`
- THEN the result is true

#### Scenario: large unequal nested numbers

- GIVEN nested composite values containing integers beyond exact f64 precision
- WHEN their corresponding numbers differ
- THEN equality returns false without rounding them into equality

### Requirement: arrays compare in order

Arrays SHALL be equal only when they have equal length and every corresponding
value is recursively equal.

#### Scenario: reversed elements

- GIVEN arrays containing the same values in different orders
- WHEN they are compared
- THEN equality returns false

### Requirement: objects compare by keys and recursive values

Objects SHALL be equal only when they have the same keys and every value under
the same key is recursively equal. Object insertion order SHALL NOT affect the
result.

#### Scenario: reordered object fields

- GIVEN two objects with the same fields in different source order
- AND corresponding nested numbers are equal under numeric semantics
- WHEN the objects are compared
- THEN equality returns true

### Requirement: nested equality remains strict by JSON type

The evaluator SHALL return `ExpressionEvaluation` when corresponding nested
values have different JSON types.

#### Scenario: nested number and string

- GIVEN corresponding object fields containing number `1` and string `"1"`
- WHEN the objects are compared
- THEN evaluation fails with `ExpressionEvaluation`

### Requirement: membership uses recursive composite equality

`in`, `not in`, and `list.contains` SHALL use the same recursive equality
contract for composite candidates.

#### Scenario: array member with mixed numeric representation

- GIVEN a collection containing `[1]`
- WHEN membership searches for `[1.0]`
- THEN membership returns true
