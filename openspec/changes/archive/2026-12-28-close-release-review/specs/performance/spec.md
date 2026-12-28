## ADDED Requirements

### Requirement: Release performance controls

The project SHALL retain reproducible full-hit joins, dense variable reads and equal-rank policy comparisons against fixed inputs, preserving policy order, resource accounting, host callback order and result identity.

#### Scenario: Retesting small historical regressions

- **WHEN** a maintainer compares historical and current execution
- **THEN** the report distinguishes release references from a paired working-tree control and describes latency, allocation and counter checks
- **AND** a change in raw timing alone does not relax any semantic or resource boundary
