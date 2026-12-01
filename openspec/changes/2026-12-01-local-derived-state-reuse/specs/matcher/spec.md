## ADDED Requirements

### Requirement: lifecycle mutations retain unaffected derived state

The incremental matcher SHALL preserve evaluations and frontiers that do not
depend on the changed FactHandle. It SHALL remove dependent records before
local propagation and SHALL produce the same settled Matches as the scan
oracle.

#### Scenario: update changes one joined Fact

- **GIVEN** a path with multiple prefixes and one updated FactHandle
- **WHEN** the Fact is updated
- **THEN** only evaluations and downstream frontiers containing that handle are
  recomputed
- **AND** unaffected prefixes retain their stored results and ordering

#### Scenario: retract rewinds an earlier candidate

- **GIVEN** an ordered `exists` or `not` frontier that stopped after a Fact
- **WHEN** an earlier candidate is retracted
- **THEN** the frontier resumes at the removed candidate's position
- **AND** later candidates preserve canonical witness and error order

#### Scenario: insert routes one new candidate

- **WHEN** a new Fact is inserted into an affected path
- **THEN** the existing records remain available
- **AND** the new Fact is evaluated at each matching Pattern entry in source order

#### Scenario: unrelated quantified prefix keeps its frontier

- **GIVEN** a joined path with quantified frontiers for two different prefixes
- **WHEN** a Fact changes for only one prefix and lookup excludes it from the other prefix
- **THEN** the other prefix keeps its witness or cursor unchanged
- **AND** the settled Matches remain equal to the scan oracle

### Requirement: local derived-state mutation is transactional

Local invalidation and propagation SHALL preserve resource-limit errors and
restore the exact previous state when propagation fails. Rollback SHALL restore
derived maps, reverse links, usage totals, Memory, and lookup buckets.

#### Scenario: propagation limit rolls back local changes

- **GIVEN** a settled path and a propagation limit that rejects the mutation
- **WHEN** an update or retract exceeds that limit
- **THEN** the mutation returns the typed resource error
- **AND** the prior Matches, records, Memory, and lookup buckets are restored
