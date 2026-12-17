## ADDED Requirements

### Requirement: indexed targets compile into steps

The compiler SHALL validate assignment paths and store field and non-negative index steps in the Plan.

#### Scenario: invalid index

- **WHEN** a target contains a malformed index even on a disabled rule
- **THEN** compilation fails at the original target

#### Scenario: valid path references absent data

- **WHEN** an index is well formed but absent from the current array
- **THEN** assignment fails during execution
