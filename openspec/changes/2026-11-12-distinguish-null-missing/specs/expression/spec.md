## ADDED Requirements

### Requirement: presence predicates distinguish null and missing

The expression engine SHALL support `exists(path)`, `is_missing(path)`, and
`is_null(path)` for one path argument.

#### Scenario: explicit null is present

- GIVEN a Fact containing `status: null`
- WHEN the expression evaluates `exists(order.status) && is_null(order.status)`
- THEN it returns true
- AND `is_missing(order.status)` returns false

#### Scenario: absent field is missing

- GIVEN a Fact with no `status` field
- WHEN the expression evaluates `is_missing(order.status)`
- THEN it returns true
- AND `exists(order.status)` and `is_null(order.status)` return false

#### Scenario: nested missing parent is missing

- GIVEN a Fact with no `profile` field
- WHEN the expression evaluates `is_missing(order.profile.email)`
- THEN it returns true
