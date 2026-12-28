# Spec: Incremental Matching Architecture M9.4

## ADDED Requirements

### Requirement: matching topology and runtime state have separate owners

The Plan SHALL own only immutable matching topology and compiled rule data,
while each execution or future persistent runtime SHALL own all Fact-dependent
network state.

#### Scenario: cached Plan is reused

- GIVEN two Engines reuse one cached Plan
- WHEN they evaluate different Fact sets
- THEN they may share immutable matching topology
- AND they do not share Facts, node memories, partial bindings, quantified
  frontier state, or Hits

### Requirement: incremental bindings use stable Fact identity

Incremental node memories and bindings SHALL refer to a stable internal Fact
identity rather than a mutable collection position.

#### Scenario: an earlier Fact is retracted

- GIVEN bindings refer to multiple stored Facts
- WHEN an earlier stored Fact is retracted
- THEN unrelated bindings continue to refer to their original Facts
- AND no binding is redirected by vector compaction or index reuse

### Requirement: Fact-derived state remains runtime-local

Fact-derived indexes and match state SHALL remain owned by one runtime.
This includes Alpha results, Join buckets, partial bindings, quantified
witness/frontier state, reverse dependencies, and current Hits; none may enter
Plan Cache.

#### Scenario: repeated stateless execution

- GIVEN one Engine executes twice
- WHEN the first execution creates incremental node state
- THEN the second execution starts with empty runtime state
- AND cannot observe matches or indexes from the first execution

### Requirement: network optimization preserves layer boundaries

Incremental matching SHALL continue to produce Hits before hit policy and action
execution, and SHALL NOT move flow orchestration or host side effects into the
matching network.

#### Scenario: terminal match is produced

- GIVEN incremental propagation reaches a rule terminal
- WHEN a Hit is created
- THEN hit policy still selects from the valid Hit set
- AND the action executor remains the only runtime layer that applies actions
