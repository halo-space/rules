## ADDED Requirements

### Requirement: incremental equality Joins use path-local lookup

For an incremental path stage with compiled equality lookup descriptors, the matcher MUST select candidates from a lookup owned by that path and stage before evaluating the Join predicate.

#### Scenario: matching key selects only correlated candidates

- **GIVEN** a path whose later Pattern joins on a scalar or composite field
- **WHEN** the path is settled with multiple candidate Facts
- **THEN** only candidates with matching previous binding keys are evaluated
- **AND** returned candidates preserve Memory order

#### Scenario: unsupported keys preserve scan semantics

- **GIVEN** a candidate set containing a value that cannot produce an indexed
  key or mixed key shapes
- **WHEN** the path is settled
- **THEN** the matcher falls back to the existing full candidate scan
- **AND** strict errors and hit order remain unchanged
