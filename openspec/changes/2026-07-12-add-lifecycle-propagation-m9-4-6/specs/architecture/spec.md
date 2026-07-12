# Spec: Internal Lifecycle Architecture M9.4.6

## ADDED Requirements

### Requirement: lifecycle state remains runtime-owned

The system SHALL keep Fact identity, revisions, reverse dependencies,
frontiers, prefixes, and Hits owned by one internal Network runtime and SHALL
NOT store them in Plan or Cache.

#### Scenario: cached topology is reused

- GIVEN two runtimes share one compiled Network topology
- WHEN each runtime applies different lifecycle mutations
- THEN their Facts, revisions, dependencies, frontiers, and Hits remain
  isolated

### Requirement: production execution remains unchanged

`Engine::execute` SHALL continue using the scan matcher. The lifecycle
Network SHALL remain crate-internal and test-only until separate parity,
aggregate-state-limit, and benchmark gates are accepted.

#### Scenario: stateless Engine executes after lifecycle support is added

- GIVEN lifecycle propagation exists internally
- WHEN a caller invokes `Engine::execute`
- THEN matching still uses the scan matcher
- AND no public stateful runtime API is exposed
