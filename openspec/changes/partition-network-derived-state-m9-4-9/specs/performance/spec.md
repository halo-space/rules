## ADDED Requirements

### Requirement: unrelated scaling includes retained rule-path state

Lifecycle measurement SHALL keep the affected path size constant while
increasing unrelated compiled rule paths, their Facts, and their retained
derived records.

#### Scenario: unrelated paths increase

- **WHEN** the same order update and retract run with increasing unrelated rule paths
- **THEN** Criterion reports checkpoint-only mutation series separately from snapshot materialization
- **AND** transaction checkpoint cost does not require scanning those paths
