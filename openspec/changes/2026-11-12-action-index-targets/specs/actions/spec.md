## ADDED Requirements

### Requirement: assign supports indexed targets

An assign action SHALL support non-negative numeric array indexes while
requiring all intermediate containers and indexes to exist.

#### Scenario: assign updates an array element

- GIVEN `order.items[0]` is an existing object
- WHEN an action assigns `order.items[0].price`
- THEN that element is updated
