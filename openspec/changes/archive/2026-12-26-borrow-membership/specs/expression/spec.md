## ADDED Requirements

### Requirement: Membership checks precede ordered comparison

Membership SHALL evaluate the left operand before the right and enforce
the complete value depth and byte limits on each reached operand before any
element comparison. Only a successful immutable array check under the same
scope limits MAY be reused. The comparison result SHALL NOT be reused.
Independent array and argument budgets and lazy variable evaluation retain
their original behavior.

#### Scenario: A first hit has an oversized tail

- **WHEN** the first element matches but a later element makes the list too deep or too large
- **THEN** the original limit error and its source are reported before membership succeeds

#### Scenario: Skipped work and strict membership

- **WHEN** an enclosing boolean operation skips membership
- **THEN** the skipped branch performs no read or validation
- **AND** when membership is reached, list construction finishes before ordered comparison stops at a match or a preceding comparison error

#### Scenario: Changed values or budgets

- **WHEN** a candidate supplies a different array at the same path or a shared plan runs under stricter limits
- **THEN** an earlier successful check cannot exempt the new operand or hide the new limit error
