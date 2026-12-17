## ADDED Requirements

### Requirement: prepare static payloads once per plan

Plan construction SHALL evaluate each payload exactly once in declaration order under compile limits, allowing references only to earlier payloads. Invalid expressions, type mismatches and evaluation errors SHALL fail construction at the original declaration. Scan, actions and incremental matching SHALL share immutable prepared values.

#### Scenario: invalid arithmetic

- **WHEN** an expression divides by zero
- **THEN** construction fails in the compile phase at the payload expression
- **AND** no plan enters the cache

#### Scenario: repeated execution

- **WHEN** the same plan runs with different facts
- **THEN** static values are reused while fact-dependent variables remain isolated
