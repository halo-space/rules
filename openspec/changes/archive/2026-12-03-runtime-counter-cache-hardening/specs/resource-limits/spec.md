## ADDED Requirements

### Requirement: runtime counters reject representational overflow

Runtime counters SHALL use checked increments and SHALL return
`ErrorCode::ResourceLimitExceeded` when the next counter value cannot be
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
