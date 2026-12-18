## MODIFIED Requirements

### Requirement: cache recency remains deterministic at clock exhaustion

The Plan Cache SHALL maintain a total order of access without a finite recency counter. Touch and removal of the oldest entry SHALL take expected constant time per entry. Eviction SHALL preserve the order across any number of accesses.

#### Scenario: access follows the maximum clock value

- **WHEN** an access sequence spans the former u64::MAX clock boundary
- **THEN** the most recently touched entry survives and insertion removes the least recently touched entry

#### Scenario: Serialized concurrent touches

- **WHEN** multiple requests access the same cache
- **THEN** the lock establishes access order without timestamp ties or dependence on hash iteration order
