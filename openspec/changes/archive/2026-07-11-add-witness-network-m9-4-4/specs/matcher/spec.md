# Spec: Ordered Witness Network Matching M9.4.4

## MODIFIED Requirements

### Requirement: supported snapshots match the scan oracle

Settled candidate snapshots SHALL equal ScanOracle snapshots for supported
Rules containing ordered one, exists, or not Patterns with Alpha or Join
predicates.

#### Scenario: quantified Facts are inserted

- GIVEN the same supported quantified Plan and ordered Fact inserts
- WHEN State and ScanOracle settle after each insert
- THEN their matches, bindings, ordering, and errors are equal

## ADDED Requirements

### Requirement: exists uses the first ordered witness

Each reachable exists frontier SHALL evaluate candidates in FactHandle order
until its first true result or strict error and SHALL emit at most one outgoing
prefix.

#### Scenario: later candidate follows a witness

- GIVEN an exists frontier already has a matching witness
- AND a later candidate would return a strict error
- WHEN the later candidate is inserted
- THEN it is not evaluated
- AND the existing outgoing prefix remains active

### Requirement: not invalidates output on the first witness

Each reachable not frontier SHALL emit one outgoing prefix only while all
evaluated candidates are false, and its first true witness SHALL make that
prefix and downstream Hits unreachable.

#### Scenario: witness arrives after a not Hit

- GIVEN a not frontier has no matching candidate and currently produces a Hit
- WHEN a matching candidate is inserted
- THEN the Hit is absent from the next snapshot
- AND later candidates remain unevaluated while the witness exists

### Requirement: quantified frontiers are prefix-local

A quantified Join condition SHALL maintain independent ordered frontier state
for each incoming cardinality-one bound prefix.

#### Scenario: orders exist for only one user

- GIVEN two user prefixes and an exists order Pattern joined by user id
- WHEN only one user has a matching order
- THEN only that user's prefix reaches the next Pattern

### Requirement: candidate arrival before a prefix is preserved

Creating an incoming prefix SHALL evaluate already stored candidates from the
beginning in FactHandle order.

#### Scenario: order arrives before user

- GIVEN candidate orders exist before a user prefix is created
- WHEN the user Fact is inserted
- THEN its quantified frontier evaluates the existing orders in order
- AND the snapshot equals a full scan

### Requirement: empty not frontiers are active

A reachable not frontier with no candidate Facts SHALL emit its incoming prefix.

#### Scenario: no Facts are inserted

- GIVEN a Rule contains one terminal not Pattern
- WHEN a fresh State is settled
- THEN the Rule produces one Hit with no quantified binding
