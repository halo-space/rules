# Spec: Handle-Based Scan Matching M9.4.1

## ADDED Requirements

### Requirement: handle conversion preserves scan semantics

The handle-based scan matcher SHALL preserve candidate order, binding order,
cardinality, short-circuiting, strict errors, hit policy input, and action
bindings.

#### Scenario: multi-Fact Join remains ordered

- GIVEN a user-order equality Join with interleaved input Facts
- WHEN the scan matcher uses Fact handles
- THEN matched bindings have the same order and FactRef values as before

### Requirement: scan oracle produces canonical snapshots

The crate-internal scan oracle SHALL rebuild a stateless snapshot after each
valid fixture operation and SHALL represent matches by observable rule ids and
FactRef bindings rather than internal handles.

#### Scenario: operation sequence is replayed

- GIVEN a deterministic sequence of insert, update, and retract fixture changes
- WHEN the scan oracle replays the sequence
- THEN each snapshot contains only Facts present after that change
- AND snapshot ordering follows the current scan matcher

### Requirement: scan errors remain comparable

The scan oracle SHALL retain the complete Error metadata returned by matching,
including code, rule id, path, and message.

#### Scenario: strict error is reached

- GIVEN a fixture whose rule expression returns a strict evaluation error
- WHEN the oracle produces a snapshot
- THEN the error is returned rather than converted to no-match
- AND its metadata can be compared with a future incremental backend
