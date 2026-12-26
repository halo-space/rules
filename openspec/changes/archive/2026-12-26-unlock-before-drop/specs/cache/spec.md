## ADDED Requirements

### Requirement: Removed plans are released after unlocking

The cache SHALL commit entry changes, recency and estimated byte accounting
under its existing mutex. It SHALL release removed plans and unused compiled
candidates outside that mutex on the calling thread.

#### Scenario: Clearing releases the last plan reference

- **WHEN** a caller clears the cache and a removed plan is destroyed
- **THEN** another caller can acquire the cache mutex during destruction
- **AND** no detached entry or charge remains visible

#### Scenario: Publication needs one or more victims

- **WHEN** capacity or estimated bytes require eviction
- **THEN** only the required LRU prefix is detached and the new entry is charged once
- **AND** removed plans are released after publication is visible

#### Scenario: Concurrent publication loses

- **WHEN** another caller has already published the same key
- **THEN** the existing plan becomes most recent and is returned
- **AND** the duplicate plan is released outside the lock without changing the charge
