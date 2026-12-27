## ADDED Requirements

### Requirement: Membership borrows constructed lists

A membership search over an evaluated array literal SHALL reuse the evaluated operands without copying referenced fields into a second JSON array. The three search forms SHALL share strict ordered equality, preserving their own expression evaluation order and limits. No element comparison SHALL start before construction and its checks succeed.

#### Scenario: A borrowed first member matches

- **WHEN** a list literal contains repeated large input fields after a matching first item
- **THEN** each reached element still contributes to the logical array budget
- **AND** comparing the list does not allocate copies of those fields

#### Scenario: A later evaluation fails

- **WHEN** a reached member matches or has an incompatible type but a later element fails evaluation or a budget check
- **THEN** the original evaluation failure and source take precedence over comparison

#### Scenario: Comparison stops in order

- **WHEN** a fully constructed list is searched
- **THEN** the first match skips subsequent comparisons and an earlier type error is preserved
- **AND** not in negates only the successful search result before checking the final boolean budget

#### Scenario: A maintainer compares costs

- **WHEN** the literal membership workload is run
- **THEN** allocation counts, peak extra live bytes and separate latency samples cover first hits, last hits and misses with list.contains as a control
