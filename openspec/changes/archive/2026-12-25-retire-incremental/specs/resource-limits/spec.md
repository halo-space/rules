## MODIFIED Requirements

### Requirement: prefix boundaries use existing limits

The scanner SHALL enforce max_bindings after each successful Pattern prefix and max_hits after each completed Rule before policy selection.

#### Scenario: Intermediate prefix exceeds binding limit

- **WHEN** the first Pattern creates too many bindings
- **THEN** execution returns ResourceLimitExceeded before evaluating later Patterns

### Requirement: quantified candidate accounting short-circuits

Canonical candidate-visit accounting SHALL stop at the first quantified witness
or strict error and SHALL NOT charge suppressed later candidates.

#### Scenario: exists witness precedes an error candidate

- GIVEN an exists Pattern whose first candidate matches
- AND a later candidate would error
- WHEN the engine runs with a tight visit budget
- THEN only work through the witness consumes candidate visits
- AND the later candidate neither consumes budget nor reports its error

## REMOVED Requirements

### Requirement: candidate snapshots reproduce current limit results

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: production integration waits for propagation-time bounds

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: candidate and scan limit results remain comparable

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.
