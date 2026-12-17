## ADDED Requirements

### Requirement: staged results respect the decision budget

The engine SHALL check cumulative append-only result bytes before storing each item and check the final compact JSON including facts and stats without allocating a full encoding.

#### Scenario: repeated events exceed the output budget

- **WHEN** staged events exceed max_decision_bytes
- **THEN** execution stops before later actions and returns ResourceLimitExceeded without a partial Decision
