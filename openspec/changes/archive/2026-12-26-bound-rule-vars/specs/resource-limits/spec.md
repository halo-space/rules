## ADDED Requirements

### Requirement: Retained rule variable bytes

Rule `limits::Run.max_vars_bytes` SHALL default to 33,554,432 bytes and
bound the sum of compact JSON lengths of owned lazy variable results in one
candidate or one action. The engine SHALL charge only the first successful
store of each source, without keys or outer framing. It SHALL exclude borrowed
immutable fact and payload values and SHALL check before cloning a projection
of a local result. The limit SHALL be independent of per-value, function call,
input, decision and Flow variable limits.

#### Scenario: Exact fit and excess

- **WHEN** a store brings the total to the configured maximum
- **THEN** the store succeeds, and a subsequent store beyond the maximum fails with `ResourceLimitExceeded`, limit location `variable bytes` and the offending declaration's expression path

#### Scenario: Reuse, borrowing and short circuit

- **WHEN** a source is read repeatedly or through aliases, another declaration borrows a fact field or static payload and a third declaration is skipped
- **THEN** only the owned source value is charged once and the skipped declaration causes no call or charge

#### Scenario: Fresh scope and shared plan

- **WHEN** evaluation advances to another candidate, prefix, action, batch item or execution
- **THEN** previous variable byte usage is discarded even for sparse resets, and each engine applies its own runtime limit when using a cached plan

#### Scenario: Nested failure

- **WHEN** evaluation of an outer variable demands an inner variable and storing the inner result exceeds the variable budget
- **THEN** the error identifies the inner declaration and rule through ordinary execution, observation, explanation and the Flow decision cause

#### Scenario: Earlier failure

- **WHEN** the source expression fails evaluation or exceeds a per-value or host limit before a result is available
- **THEN** that failure wins and later expressions are not evaluated
