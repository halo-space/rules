## ADDED Requirements

### Requirement: Transport depth is independent of local admission

Encoding a complete JSON envelope SHALL NOT change local rule or Flow
admission limits, execution counters, ownership, disposal or the behavior
of ordinary serialization. Borrowed encoding SHALL stop traversal at the
first excessive container even on an unchecked deep input.

#### Scenario: A local value needs the full depth allowance

- **WHEN** a fact data object or a message payload uses 127 containers within its own budget
- **THEN** local admission and execution continue to succeed
- **AND** a rejected transport envelope leaves the original value reusable

#### Scenario: Unchecked deep input is released

- **WHEN** an unchecked fact, message or variable contains 20,000 nested containers
- **THEN** bounded encoding returns a limit error and the owner can still safely release it
