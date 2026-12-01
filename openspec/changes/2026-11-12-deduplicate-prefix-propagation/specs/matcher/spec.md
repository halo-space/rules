## ADDED Requirements

### Requirement: downstream prefix propagation is deduplicated

During one incremental path rebuild, the matcher MUST propagate an equivalent
downstream `(path, Pattern position, ordered prefix)` state at most once after
the designated inserted Pattern has been consumed.

#### Scenario: insertion positions converge on one prefix

- **GIVEN** a path with repeated Fact types or multiple insertion positions
- **WHEN** two propagation branches reach the same downstream ordered prefix
- **THEN** the downstream stages are evaluated once
- **AND** the settled snapshot and strict error precedence remain unchanged

#### Scenario: the inserted Pattern remains position-specific

- **GIVEN** a newly inserted Fact is fixed at a later Pattern position
- **WHEN** an earlier prefix is evaluated during propagation
- **THEN** the branch still evaluates the designated inserted candidate
- **AND** no valid tuple containing that handle is skipped
