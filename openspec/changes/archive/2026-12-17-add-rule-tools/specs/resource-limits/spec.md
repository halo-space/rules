## ADDED Requirements

### Requirement: Custom function limits

The engine SHALL enforce max_calls before custom dispatch and max_call_bytes on cumulative compact JSON return values. Returned containers SHALL respect max_expression_depth. Compilation and each invocation of the engine SHALL have separate budgets, with one shared budget across all scopes within that phase.

#### Scenario: Matching exhausts the budget

- **WHEN** the last allowed call is made during matching and an action needs another call
- **THEN** the action fails with ResourceLimitExceeded before the callback runs

#### Scenario: Payload and run limits

- **WHEN** preparing static payloads consumes the compilation budget exactly
- **THEN** each later execution begins with a full independent budget

#### Scenario: Excess result

- **WHEN** the next custom result exceeds the byte or depth bound
- **THEN** evaluation stops before the result can be used
