## ADDED Requirements

### Requirement: expressions support typed index access

The expression engine SHALL support non-negative numeric array indexes and
quoted object keys after a path segment.

#### Scenario: array index resolves a nested value

- GIVEN an order with an items array
- WHEN the expression evaluates `order.items[0].price`
- THEN it returns the first item's price

#### Scenario: quoted key resolves a non-identifier field

- GIVEN a payload with a `risk-level` key
- WHEN the expression evaluates `payload["risk-level"]`
- THEN it returns that key's value

#### Scenario: missing index is null and missing

- GIVEN an array with one element
- WHEN the expression evaluates `is_missing(order.items[2])`
- THEN it returns true
- AND ordinary evaluation of `order.items[2]` returns null
