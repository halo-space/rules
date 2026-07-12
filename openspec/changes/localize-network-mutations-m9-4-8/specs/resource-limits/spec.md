## ADDED Requirements

### Requirement: propagation candidate work is bounded

Bulk load and each lifecycle mutation SHALL count candidate visits across all
paths rebuilt by that operation and SHALL fail before exceeding
`max_candidate_visits`.

#### Scenario: affected-path update exceeds candidate visits

- **WHEN** an update requires one more propagation candidate visit than allowed
- **THEN** it returns `ResourceLimitExceeded` with the affected rule ID
- **AND** the exact pre-update State is restored

### Requirement: moved path state retains aggregate accounting

Replacing affected paths SHALL enforce aggregate evaluation, frontier, and
dependency limits against the combination of preserved unaffected records and
new affected records.

#### Scenario: replacement exceeds a live-state limit

- **WHEN** new affected records plus preserved unrelated records exceed a configured limit
- **THEN** the lifecycle operation fails
- **AND** all old affected and unrelated records are restored without truncation
