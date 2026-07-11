# Spec: Ordered Join Network Matching M9.4.3

## MODIFIED Requirements

### Requirement: supported snapshots match the scan oracle

Settled candidate snapshots SHALL equal ScanOracle snapshots for supported
cardinality-one Rules with one or more Patterns and Alpha or Join predicates.

#### Scenario: initial and later Facts are inserted

- GIVEN the same supported multi-Pattern Plan and initial Facts
- WHEN Facts are inserted into State in input order
- THEN the settled snapshot equals the scan snapshot
- AND after another insert both snapshots remain equal

## ADDED Requirements

### Requirement: Join propagation uses previous bindings

For a cardinality-one Pattern, a Join predicate SHALL evaluate with the current
candidate and all bindings from previous Patterns.

#### Scenario: order joins to user

- GIVEN a user Pattern precedes an order Pattern
- AND the order condition compares order.userId with user.id
- WHEN matching Facts are inserted
- THEN only corresponding user-order tuples become Hits

### Requirement: inserted Facts extend existing paths

Inserting a Fact SHALL enumerate only combinations containing its handle while
allowing existing Facts in other Pattern positions.

#### Scenario: later Pattern completes a tuple

- GIVEN a user Fact is already present
- AND no matching order Fact is present
- WHEN the order Fact is inserted
- THEN one new joined tuple and Hit are created

#### Scenario: earlier Pattern arrives after later Facts

- GIVEN order Facts are already present
- AND no user Fact is present
- WHEN a matching user Fact is inserted
- THEN the existing order candidates are joined
- AND the same Hits as a full scan are produced

### Requirement: prefix evaluations are deduplicated

The candidate SHALL create at most one evaluation and one terminal Hit for one
Rule, Pattern position, and ordered FactHandle prefix.

#### Scenario: repeated Fact type Patterns

- GIVEN two cardinality-one Patterns use the same Fact type
- WHEN one inserted Fact can occupy either Pattern position
- THEN each logical ordered tuple appears once
- AND no duplicate Hit is emitted

### Requirement: Join errors preserve source semantics

Join propagation SHALL preserve previous-binding visibility, predicate order,
left-to-right short-circuiting, and canonical error precedence.

#### Scenario: false Join suppresses later error

- GIVEN an earlier Join predicate is false
- AND a later Alpha predicate would return a strict error
- WHEN the tuple is evaluated
- THEN the later predicate is not evaluated
- AND the scan and candidate errors remain equal
