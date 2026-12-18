## ADDED Requirements

### Requirement: Event provenance

Every decision event SHALL expose the originating rule_id as ruleId in JSON and count it against the decision budget before rendering.

#### Scenario: Same event name

- **WHEN** two rules emit events with the same name
- **THEN** consumers can identify both rules and an insufficient budget still rejects the entire decision
