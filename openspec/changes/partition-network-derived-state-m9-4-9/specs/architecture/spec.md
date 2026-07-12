## ADDED Requirements

### Requirement: derived records are physically owned by rule path

The internal Network SHALL store evaluations, frontiers, Alpha results, and
reverse dependencies in source-ordered rule-path containers rather than global
maps that require predicate partitioning during lifecycle transactions.

#### Scenario: one path changes among many populated paths

- **WHEN** a lifecycle operation selects one rule path
- **THEN** its checkpoint moves only that path's derived-record container
- **AND** unrelated path containers are neither scanned, copied, nor removed

### Requirement: checkpoint orchestration has explicit ownership and naming

The mutation module SHALL own selected-path checkpoint, rebuild, and rollback
orchestration, and helper names SHALL describe that transaction behavior without
repeating the containing module name.

#### Scenario: selected-path rebuild fails

- **WHEN** propagation returns an error after a tentative Memory mutation
- **THEN** the rebuild-or-rollback helper discards new selected-path records
- **AND** it restores the prior path checkpoint and Memory undo value
