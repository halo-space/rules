# Spec: Insert-Only Alpha Network Matching M9.4.2

## ADDED Requirements

### Requirement: inserted Facts route by type

State insertion SHALL evaluate only Alpha paths registered for the inserted
Fact type and SHALL retain path and Fact insertion order.

#### Scenario: unrelated Fact is inserted

- GIVEN a Network contains only order Alpha paths
- WHEN a user Fact is inserted
- THEN no order predicate is evaluated
- AND the current order snapshot is unchanged

### Requirement: supported snapshots match the scan oracle

Settled candidate snapshots SHALL equal ScanOracle snapshots for supported
single-Pattern cardinality one Alpha-only rules.

#### Scenario: initial and later Facts are inserted

- GIVEN the same supported Plan and initial Facts
- WHEN Facts are inserted into State in input order
- THEN the settled snapshot equals the scan snapshot
- AND after another insert both snapshots remain equal

### Requirement: settling preserves canonical error precedence

Candidate snapshot settling SHALL report stored strict expression errors in rule
source order and Fact insertion order rather than discovery time.

#### Scenario: later rule error is discovered first

- GIVEN a later rule errors for an earlier inserted Fact
- AND an earlier rule errors for a later inserted Fact
- WHEN the candidate snapshot is settled
- THEN the earlier rule error is returned
- AND its metadata equals the scan oracle error

### Requirement: hit policy consumes canonical candidate Hits

Candidate snapshot settling SHALL create ordered Hits before applying the
existing all, first, priority, or unique hit policy.

#### Scenario: priority rules match

- GIVEN supported rules with different salience values match inserted Facts
- WHEN the candidate snapshot is settled with priority policy
- THEN it selects the same ordered matches as the scan oracle
