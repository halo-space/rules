## ADDED Requirements

### Requirement: Single-pass rule diagnostics

Ordinary and observed execution SHALL produce the same decision counters without building explanation rows. The declared enabled pattern count SHALL be prepared with the plan. Hits SHALL borrow rule metadata until an owned result is needed. Explanation SHALL record only reached patterns and SHALL NOT repeat matching or actions.

#### Scenario: Admission fails

- **WHEN** an explained input fails conversion or validation
- **THEN** execution creates no per-rule rows and returns the same error with no reached steps

#### Scenario: A mixed decision

- **WHEN** a policy selects some hits with assignments, events and commands
- **THEN** summary counters correspond to the committed results, completion receives those counters, and explanation preserves declaration order and policy counts
