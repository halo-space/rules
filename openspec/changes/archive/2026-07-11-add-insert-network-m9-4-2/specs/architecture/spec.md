# Spec: Insert-Only Alpha Network Architecture M9.4.2

## ADDED Requirements

### Requirement: candidate topology and state have separate owners

The test candidate Network SHALL own only immutable rule-local Alpha topology,
while State SHALL own Facts, handles, evaluation results, and Hits.

#### Scenario: two states use one network

- GIVEN one compiled candidate Network
- WHEN two States insert different Facts
- THEN they share only immutable topology
- AND their handles, evaluations, and snapshots remain isolated

### Requirement: unsupported shapes are rejected explicitly

Candidate Network compilation SHALL reject unsupported Patterns or cardinality
without invoking the scan matcher as a fallback.

#### Scenario: multi-pattern rule is compiled

- GIVEN a Rule contains two Patterns
- WHEN candidate Network compilation is attempted
- THEN it returns an explicit unsupported result
- AND no partial Network is executed

### Requirement: candidate network remains non-production

M9.4.2 SHALL keep the candidate Network crate-internal and test-only and SHALL
NOT change Engine::execute or add runtime backend selection.

#### Scenario: existing Engine executes

- GIVEN an application calls Engine::execute
- WHEN M9.4.2 is present
- THEN the existing scan matcher remains the production path
- AND no Network configuration is visible to the caller
