## ADDED Requirements

### Requirement: Equality storage follows nesting depth

Successful scalar equality SHALL avoid allocating a traversal stack. A single
`in`, `not in` or `list.contains` search SHALL share traversal storage across
visited values and release it when the search ends. Only the maximum active
nesting depth SHALL determine the needed traversal capacity.

#### Scenario: A long scalar search misses

- **WHEN** all array elements are scalars comparable with the needle and none matches
- **THEN** extending the search SHALL NOT create an allocation per comparison

#### Scenario: A nested search continues after a mismatch

- **WHEN** a nested comparison short-circuits with unfinished siblings
- **THEN** the next candidate SHALL start with no pending comparisons
- **AND** the first match or first reached type error SHALL stop the search

#### Scenario: A maintainer compares membership costs

- **WHEN** the comparison workload runs before and after a change
- **THEN** it SHALL measure allocation calls and uninstrumented latency separately for fixed input sizes and match positions
- **AND** the measurement SHALL stay outside production packages
