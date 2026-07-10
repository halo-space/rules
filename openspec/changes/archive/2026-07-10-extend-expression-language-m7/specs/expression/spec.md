# Spec: Expression Language M7

## ADDED Requirements

### Requirement: arithmetic is numeric and checked

The expression runtime SHALL evaluate numeric arithmetic without implicit type
conversion and SHALL reject overflow and division by zero.

#### Scenario: checked integer calculation

- GIVEN expression `(order.amount + order.fee) * 2`
- WHEN both fields are integers and the result is representable
- THEN evaluation returns an integer JSON number

#### Scenario: division by zero

- GIVEN expression `order.amount / 0`
- WHEN it is evaluated
- THEN evaluation fails with `ExpressionEvaluation`

### Requirement: membership uses arrays and strict equality

The expression runtime SHALL support `in` and `not in` with an array right
operand and strict element equality.

#### Scenario: value belongs to literal array

- GIVEN expression `user.level in ['vip', 'svip']`
- WHEN `user.level` is `vip`
- THEN evaluation returns `true`

### Requirement: built-in functions are pure

The expression runtime SHALL expose only the documented built-in string, list,
and date functions and SHALL NOT dispatch them through invocation commands.

#### Scenario: string function

- GIVEN expression `string.contains(user.name, 'risk')`
- WHEN it is evaluated
- THEN evaluation returns whether the substring is present

#### Scenario: unknown function

- GIVEN expression `host.call(user.id)`
- WHEN the rule is compiled
- THEN compilation fails before execution

### Requirement: date functions require explicit timestamps

Date functions SHALL parse RFC 3339 timestamps with explicit offsets.

#### Scenario: inclusive date range

- GIVEN expression `date.between(order.createdAt, start.value, end.value)`
- AND all arguments are valid RFC 3339 timestamps
- WHEN the value equals a boundary
- THEN evaluation returns `true`
