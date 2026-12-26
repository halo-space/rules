## MODIFIED Requirements

### Requirement: callers can select explicit limits

The rules crate SHALL accept a single Limits through Compiler::with_limits with independent compile and run groups. Both groups SHALL retain finite defaults and max_* names without flat aliases. The complete compile group SHALL participate in plan cache identity. Engine::limits SHALL return only the run group.

#### Scenario: small execution budget

- **WHEN** a host reduces the run binding limit on a cache hit
- **THEN** the engine uses that limit without changing plan identity

#### Scenario: strict compilation after a permissive build

- **WHEN** a host changes a compile limit and reuses a cache
- **THEN** the previous plan cannot bypass the new limit

### Requirement: Custom function limits

Each group SHALL independently configure max_calls, max_call_bytes and max_args_bytes. The engine SHALL check argument bytes and call count before custom dispatch, and cumulative result bytes after dispatch. Function result depth SHALL be bounded before serialization by compile.max_expression_depth during static preparation and run.max_value_depth during execution. All scopes in one phase SHALL share counters, with fresh counters for each execution.

#### Scenario: Matching exhausts the budget

- **WHEN** the last allowed call is made during matching and an action needs another call
- **THEN** the action fails with ResourceLimitExceeded before the callback runs

#### Scenario: Payload and run limits

- **WHEN** a static callback fits the compile budget and run allows no callbacks
- **THEN** preparation succeeds and execution rejects the first runtime callback

#### Scenario: Excess result

- **WHEN** the next custom result exceeds the phase's byte or depth bound
- **THEN** evaluation stops before the result can be used
