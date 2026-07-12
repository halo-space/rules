## ADDED Requirements

### Requirement: dependency accounting is overflow-safe

Every dependency-link total and aggregate transition SHALL use checked
arithmetic at the owning collection boundary and SHALL NOT panic, wrap, or
bypass the configured limit.

#### Scenario: dependency total cannot be represented

- **WHEN** dependency accounting would exceed `usize`
- **THEN** the operation returns `ResourceLimitExceeded`
- **AND** the prior live usage and derived records remain unchanged

### Requirement: revision overflow does not partially update Memory

Memory SHALL confirm that a live Fact revision can advance before moving the
prior Fact or changing its slot.

#### Scenario: update reaches the revision boundary

- **WHEN** an update targets a live Fact whose revision is `u64::MAX`
- **THEN** the update returns `ResourceLimitExceeded`
- **AND** the prior Fact, revision, type index, identities, and derived records remain unchanged
