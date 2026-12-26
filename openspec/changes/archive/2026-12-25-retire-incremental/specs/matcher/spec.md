## ADDED Requirements

### Requirement: Stateless replay preserves observable matches

Public Engine tests SHALL check ordered matched rule IDs and fact references for changing input snapshots across all four policies. The tests SHALL cover joins, quantified witnesses, empty negative matches, strict error order and recovery without invoking a second matcher.

#### Scenario: Orders change between executions

- **WHEN** a host adds, changes, withdraws and reinserts orders, payments or holds
- **THEN** each execution yields the expected bindings or error for that snapshot alone

#### Scenario: Multiple rules could fail

- **WHEN** a later rule could fail on an earlier fact
- **THEN** the first failing rule in source order supplies the error and path

## REMOVED Requirements

### Requirement: scan oracle produces canonical snapshots

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: scan errors remain comparable

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: inserted Facts route by type

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: supported snapshots match the scan oracle

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: settling preserves canonical error precedence

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: hit policy consumes canonical candidate Hits

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: Join propagation uses previous bindings

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: inserted Facts extend existing paths

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: prefix evaluations are deduplicated

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: Join errors preserve source semantics

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: exists uses the first ordered witness

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: not deactivates its downstream prefix on the first witness

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: quantified frontiers are prefix-local

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: candidate arrival before a prefix is preserved

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.

### Requirement: empty not frontiers are active

**Reason**: The experimental backend is retired.
**Migration**: Use independent Engine executions on complete inputs.
