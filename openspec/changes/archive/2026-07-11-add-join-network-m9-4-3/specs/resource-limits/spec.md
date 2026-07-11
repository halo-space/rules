# Spec: Ordered Join Network Limits M9.4.3

## ADDED Requirements

### Requirement: prefix boundaries use existing limits

The candidate SHALL enforce max_bindings after each successful Pattern prefix
and SHALL enforce max_hits after each completed Rule before applying hit policy.

#### Scenario: intermediate prefix exceeds binding limit

- GIVEN a first Pattern creates more bindings than max_bindings
- WHEN the candidate settles that Pattern
- THEN it returns ResourceLimitExceeded
- AND it does not continue to later Patterns

### Requirement: candidate and scan limit results remain comparable

For supported fixtures, canonical settling SHALL report the same configured
candidate-visit and aggregate-hit boundary as ScanOracle.

#### Scenario: Join expansion exceeds candidate budget

- GIVEN a multi-Pattern Join requires more candidate visits than allowed
- WHEN both models settle
- THEN both return ResourceLimitExceeded
- AND neither truncates successful output
