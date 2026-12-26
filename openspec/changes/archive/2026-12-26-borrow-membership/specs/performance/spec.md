## ADDED Requirements

### Requirement: Repeated membership reads use bounded storage

A read-only `in` or `not in` comparison SHALL borrow path-backed JSON lists
without copying their contents. A repeated read of the same immutable payload
array within one scope SHALL avoid full revalidation while its successful
check is retained. Reuse SHALL take constant space per scope with no shared
plan mutation.

#### Scenario: A long prepared list matches at its first element

- **WHEN** multiple candidates search the same prepared list in a scope
- **THEN** the first read checks the complete list and subsequent first hits can use the checked reference
- **AND** a reproducible host workload reports timing and allocation counts for first, last and missing keys
