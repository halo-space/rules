# Spec: Expression Engine M2

## ADDED Requirements

### Requirement: expressions can parse field comparisons

The engine SHALL parse field path comparisons into an AST.

#### Scenario: numeric comparison

- GIVEN the expression `order.amount >= 10000`
- WHEN it is parsed
- THEN parsing succeeds

#### Scenario: string comparison

- GIVEN the expression `order.status == 'paid'`
- WHEN it is parsed
- THEN parsing succeeds

### Requirement: expressions can evaluate with JSON scope

The engine SHALL evaluate expressions against a JSON-backed scope.

#### Scenario: matching order

- GIVEN scope variable `order` with `{ "amount": 10000, "status": "paid" }`
- WHEN expression `order.amount >= 10000 && order.status == 'paid'` is evaluated
- THEN the result is `true`

#### Scenario: non-matching order

- GIVEN scope variable `order` with `{ "amount": 50, "status": "paid" }`
- WHEN expression `order.amount >= 10000 && order.status == 'paid'` is evaluated
- THEN the result is `false`

### Requirement: logical operators require booleans

The engine SHALL reject non-boolean operands for logical operators.

#### Scenario: invalid logical operand

- GIVEN expression `order.amount && true`
- WHEN it is evaluated
- THEN evaluation fails with `ExpressionEvaluation`
