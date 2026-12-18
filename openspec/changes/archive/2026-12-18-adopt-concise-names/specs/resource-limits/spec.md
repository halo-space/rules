## MODIFIED Requirements

### Requirement: resource failures are explicit and deterministic

Every configured or allocation resource failure SHALL return
`error::Code::ResourceLimitExceeded`, SHALL identify the active rule when known,
and SHALL NOT be converted to a no-match or truncated successful result.

#### Scenario: conditional match exceeds binding limit

- GIVEN candidate conditions that produce one binding beyond the configured
  maximum
- WHEN the additional binding is encountered
- THEN matching stops at that deterministic boundary
- AND the error identifies the active rule

### Requirement: runtime counters reject representational overflow

Runtime counters SHALL use checked increments and SHALL return
`error::Code::ResourceLimitExceeded` when the next counter value cannot be
represented as a `usize`.

#### Scenario: output counter reaches the representable boundary

- **WHEN** an event, update, or command counter would advance beyond
  `usize::MAX`
- **THEN** execution returns `ResourceLimitExceeded`
- **AND** the corresponding output vector is not extended by the failed item

#### Scenario: action counter reaches the representable boundary

- **WHEN** the selected-hit or action counter would advance beyond
  `usize::MAX`
- **THEN** execution returns `ResourceLimitExceeded`
- **AND** the counter does not wrap
