# Spec: Aggregate Network State Limits M9.4.7

## ADDED Requirements

### Requirement: live Network state is independently bounded

The internal Network SHALL enforce caller-controlled aggregate limits for live
evaluation records, quantified frontier records, and reverse-dependency links.

#### Scenario: one evaluation exceeds the boundary

- GIVEN live evaluation state is at its configured maximum
- WHEN an operation needs one additional evaluation record
- THEN it fails with `ResourceLimitExceeded`
- AND no valid state is silently evicted

### Requirement: state-growing operations are transactional

The internal Network SHALL restore the exact pre-operation runtime state when
validation, allocation, propagation, or aggregate-state accounting fails.

#### Scenario: update exceeds the dependency boundary

- GIVEN a settled runtime and an update that would exceed the dependency limit
- WHEN the update is attempted
- THEN the operation returns `ResourceLimitExceeded`
- AND the old Fact revision, snapshot, frontiers, and dependencies remain
  current
