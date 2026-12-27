## ADDED Requirements

### Requirement: Variable storage follows actual use

A scope SHALL allocate no heap storage for variable slots before a successful
write and SHALL store a single source result without a heap table regardless
of declaration count or source index. Additional storage SHALL preserve
published references, lazy evaluation order, alias identity, host calls,
failure paths and variable budgets. Candidate changes SHALL release only
initialized results and reset their byte charge. Prefixes and actions SHALL
start with independent results.

#### Scenario: A skipped or unused variable set

- **WHEN** a prefix or action uses only ordinary fields or skips all variables
- **THEN** no per-scope variable table is allocated and no variable is evaluated

#### Scenario: A source and its aliases

- **WHEN** one high-index source is read through several names
- **THEN** the source runs once per candidate or action and uses no heap table
- **AND** a later failed store leaves previous results and charges unchanged

#### Scenario: A larger read set

- **WHEN** evaluation writes additional independent sources while earlier values are borrowed
- **THEN** the earlier references remain valid and each distinct call occurs in the original order
- **AND** the next candidate cannot observe any previous value

#### Scenario: Reproducible measurements

- **WHEN** measuring variable initialization costs
- **THEN** the host records allocation calls, peak live byte growth and separate elapsed times for nonempty joins and actions with zero, sparse and dense reads
