## ADDED Requirements

### Requirement: bulk load builds each rule path once

The candidate Network SHALL provide internal batch construction that validates
and indexes Facts in input order before building every rule path once.

#### Scenario: cold state loads a valid batch

- **WHEN** a validated batch contains multiple Facts used by one rule path
- **THEN** handles and ordinals follow input order
- **AND** the path is built once from the complete Memory
- **AND** the resulting snapshot equals the scan matcher

#### Scenario: bulk load is invalid

- **WHEN** the batch exceeds Fact limits or contains invalid or duplicate Facts
- **THEN** loading fails before a State is returned

### Requirement: mutations rebuild only Fact-type-dependent paths

Insert, update, and retract SHALL select the source-ordered unique rule paths
whose Patterns reference the changed Fact type and SHALL preserve other path
state.

#### Scenario: updated Fact affects one of two rules

- **WHEN** an order is updated in a State containing an order rule and a device rule
- **THEN** the order path is rebuilt against current Memory
- **AND** the device path is not rebuilt
- **AND** the complete snapshot equals scan recomputation

#### Scenario: changed Fact type has no topology entry

- **WHEN** a valid unrelated Fact is inserted, updated, or retracted
- **THEN** Memory and external identity state change
- **AND** no derived rule path is rebuilt

### Requirement: affected-path recomputation preserves lifecycle semantics

Affected paths SHALL preserve stable handles, update revisions, retract and
reinsert ordering, strict predicate errors, and ordered `one`, `exists`, and
`not` behavior.

#### Scenario: an earlier quantified candidate changes

- **WHEN** update or retract changes a candidate before the current witness or error
- **THEN** the affected path reevaluates candidates in canonical insertion order
- **AND** its snapshot and error agree with the scan matcher

### Requirement: production matching remains unchanged

M9.4.8 SHALL keep `Engine::execute` on the scan matcher and SHALL NOT expose a
backend selector or public persistent State.

#### Scenario: existing application executes rules

- **WHEN** an application calls `Engine::execute`
- **THEN** it retains existing Rule IR, Output, action, policy, and error behavior
- **AND** candidate Network lifecycle APIs remain internal
