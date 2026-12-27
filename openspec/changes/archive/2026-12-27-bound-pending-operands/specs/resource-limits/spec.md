## ADDED Requirements

### Requirement: Pending expression bytes

Rule `limits::Compile` and `limits::Run` SHALL each provide
`max_pending_bytes` defaulting to `usize::MAX` (disabled). Existing limits
and first failures SHALL remain unchanged by default. When configured with a
finite limit, a single expression evaluation SHALL bound the compact JSON bytes of owned values waiting for a right
operand, a later argument or a later array item. Borrowed leaves SHALL cost
zero. Suspended constructed arrays SHALL include brackets and separators and
the owned parts of their elements. An unfinished group SHALL count accepted
operands only. Charges SHALL end on resumption or failure.

#### Scenario: Existing workloads

- **WHEN** a chain of owned values waits for a failing later operand and no extra cap was selected
- **THEN** the original failure, source and call order are preserved

#### Scenario: Release and transfer

- **WHEN** a child group resumes or its result becomes a pending operand
- **THEN** only the current live contributions are charged, with equality allowed, no duplication and no carry-over to another evaluation

#### Scenario: Admission order

- **WHEN** an evaluated operand must wait and would exceed the live budget
- **THEN** earlier value, depth and argument checks take precedence, otherwise the engine returns ResourceLimitExceeded for `pending bytes` at the current source before evaluating the next operand

#### Scenario: Cache isolation

- **WHEN** compilers share a cache but differ in pending byte settings
- **THEN** the compile budget participates in cache identity while the run budget remains local to each engine
