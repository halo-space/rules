## ADDED Requirements

### Requirement: Bounded rule inputs and intermediates

The engine SHALL limit aggregate compact input array bytes including fact identities before matching, bound runtime value bytes and container depth, and limit collected argument bytes before invoking functions. Short-circuited expressions SHALL consume no evaluation budget.

#### Scenario: Large combined input

- **WHEN** individual facts fit but the array exceeds its limit
- **THEN** matching and actions do not start

#### Scenario: Repeated variable expansion

- **WHEN** a variable constructs a value larger or deeper than its limit
- **THEN** execution fails even if the final decision would be small

#### Scenario: Oversized call arguments

- **WHEN** the compact argument array exceeds its limit
- **THEN** the callback is not invoked

### Requirement: Incremental template budget

Rendering SHALL enforce remaining output bytes while building strings and containers, including JSON escapes and UTF-8, without double charging the resulting action.

#### Scenario: Interpolation exceeds remaining space

- **WHEN** a prefix exceeds the remaining decision budget
- **THEN** later template expressions are not evaluated and no partial decision is returned
