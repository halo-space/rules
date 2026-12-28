## MODIFIED Requirements

### Requirement: Pending expression bytes

Rule `limits::Compile` and `limits::Run` SHALL each provide an independent
`max_pending_bytes`, defaulting to 16 MiB and 32 MiB respectively.
An explicit `usize::MAX` SHALL disable this extra check for its own phase.
For finite settings each expression evaluation SHALL bound the compact JSON
bytes of owned values waiting for a right operand, later argument or later
array item. Borrowed leaves SHALL cost zero. Suspended constructed arrays
SHALL include brackets, separators and the owned parts of their elements.
An unfinished group SHALL count accepted operands only. Charges SHALL end on
resumption or failure.

#### Scenario: Finite defaults

- **WHEN** a static payload expression or runtime expression would retain more than its default budget
- **THEN** the evaluator returns ResourceLimitExceeded for `pending bytes` at the original expression before evaluating the next operand
- **AND** the other phase and subsequent independent evaluations retain their own limits

#### Scenario: Admitted and explicitly configured workloads

- **WHEN** the pending budget admits every suspension or the host explicitly disables it
- **THEN** results, first errors, source locations, short circuits and host calls are preserved
- **AND** zero allows borrowed leaves but rejects positive pending charges

#### Scenario: Release and transfer

- **WHEN** a child group resumes or its result becomes a pending operand
- **THEN** only the current live contributions are charged, with equality allowed, no duplication and no carry-over to another evaluation

#### Scenario: Admission order

- **WHEN** an evaluated operand must wait and would exceed the live budget
- **THEN** earlier value, depth and argument checks take precedence, otherwise the engine returns ResourceLimitExceeded for `pending bytes` at the current source before evaluating the next operand

#### Scenario: Cache isolation

- **WHEN** compilers share a cache but differ in pending byte settings
- **THEN** the compile budget participates in cache identity while the run budget remains local to each engine
