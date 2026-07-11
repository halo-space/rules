# Spec: Insert-Only Candidate Limits M9.4.2

## ADDED Requirements

### Requirement: candidate snapshots reproduce current limit results

The test candidate SHALL enforce max_facts on insert and SHALL account for
max_candidate_visits, max_bindings, and max_hits in canonical settling order.

#### Scenario: Alpha matches exceed binding limit

- GIVEN one supported Alpha path matches more Facts than max_bindings
- WHEN the candidate snapshot is settled
- THEN it fails with ResourceLimitExceeded
- AND the rule id and attempted boundary match scan semantics

### Requirement: production integration waits for propagation-time bounds

The candidate Network SHALL remain test-only until actual predicate propagation
work is bounded when it occurs rather than only during later settling.

#### Scenario: candidate visit limit is small

- GIVEN inserts would evaluate more Alpha paths than the configured work budget
- WHEN M9.4.2 is reviewed for production integration
- THEN the backend is not switched
- AND propagation-time accounting is required by a later OpenSpec
