# Spec: Hit Policy over Incremental Matches M9.4

## ADDED Requirements

### Requirement: policy observes only settled valid Hits

Hit policy SHALL select from the current settled set after insert, update, and
retract invalidation is complete, and SHALL NOT select a stale Hit from an old
Fact revision.

#### Scenario: highest-salience Hit is invalidated

- GIVEN a high-salience Hit and a lower-salience Hit are currently valid
- WHEN a Fact update invalidates the high-salience Hit
- THEN priority selection considers only the remaining valid Hit

### Requirement: existing hit policies retain batch behavior

For a fresh stateless execution, incremental matching SHALL preserve the
existing `all`, `first`, `priority`, and `unique` policy results and ordering.

#### Scenario: unique policy sees two incremental Hits

- GIVEN fresh propagation creates two valid Hits
- WHEN hit policy is `unique`
- THEN execution fails with `HitPolicyConflict`

#### Scenario: first policy sees ordered incremental Hits

- GIVEN multiple valid Hits with different salience and rule sequence
- WHEN hit policy is `first`
- THEN the same Hit is selected as by the current stateless matcher

### Requirement: M9.4 does not add repeated firing semantics

M9.4 SHALL NOT consume one Hit, execute its actions, and automatically rematch
or continue firing until stable.

#### Scenario: selected action mutates a Fact

- GIVEN a selected Hit executes an `assign` action
- WHEN stateless execution continues
- THEN policy does not reopen matching for the mutated Fact
- AND no focus stack or activation group behavior is implied
