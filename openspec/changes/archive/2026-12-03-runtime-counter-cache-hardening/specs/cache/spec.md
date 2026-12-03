## ADDED Requirements

### Requirement: cache recency remains deterministic at clock exhaustion

The Plan Cache SHALL preserve least-recently-used ordering when its internal
recency clock reaches `u64::MAX`.

#### Scenario: access follows the maximum clock value

- **WHEN** a cache access occurs while the recency clock is `u64::MAX`
- **THEN** existing entries are rebased in recency order before the new access
- **AND** insertion evicts the least recently used entry

#### Scenario: equal recency values are resolved stably

- **WHEN** rebasing encounters entries with equal recency values
- **THEN** the ordered cache key determines their order
- **AND** eviction does not depend on `HashMap` iteration order
