## ADDED Requirements

### Requirement: Cache can be fully invalidated

`rules::Cache` SHALL expose a clear operation that removes all entries and
resets its estimated byte count. The operation SHALL not affect Engine or Plan
instances that already own an `Arc` to a cached plan.

#### Scenario: Clear after a version switch

- **WHEN** a host clears the old cache after activating a new definition
- **THEN** `len()` is zero, `is_empty()` is true and `bytes()` is zero
- **AND** an Engine built before the clear can still execute
