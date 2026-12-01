## ADDED Requirements

### Requirement: RuleSet payloads are immutable expression inputs

The compiler MUST accept valid `payloads` entries and make their evaluated
values available to Pattern and action expressions. Payload values MUST be
read-only during execution.

#### Scenario: literal payload is used by a Pattern

- **GIVEN** a RuleSet payload with a numeric literal value
- **WHEN** a Pattern compares a fact field with that payload
- **THEN** matching uses the declared payload value

#### Scenario: payload expression uses an earlier payload

- **GIVEN** two payloads where the second expression references the first
- **WHEN** the RuleSet executes
- **THEN** the second payload is evaluated in declaration order

#### Scenario: unknown payload reference is rejected

- **GIVEN** a payload expression or Pattern expression that references an undeclared payload
- **WHEN** the RuleSet is compiled
- **THEN** compilation fails with an invalid reference error
