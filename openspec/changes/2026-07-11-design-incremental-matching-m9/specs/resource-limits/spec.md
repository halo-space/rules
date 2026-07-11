# Spec: Incremental Matching Resource Limits M9.4

## ADDED Requirements

### Requirement: stateless incremental matching honors existing limits

An incremental backend used by `Engine::execute` SHALL enforce `max_facts`,
`max_candidate_visits`, `max_bindings`, and `max_hits` without silently
truncating matching results.

#### Scenario: incremental binding growth exceeds the limit

- GIVEN propagation would create one partial binding beyond `max_bindings`
- WHEN the additional binding is attempted
- THEN execution fails with `ResourceLimitExceeded`
- AND no partial Output is returned

### Requirement: candidate work remains explicitly accounted

Incremental propagation SHALL account for every candidate or predicate
inspection in a deterministic execution work budget. Performing less work than
the scan matcher is allowed, but uncounted work is not.

#### Scenario: indexed propagation narrows candidates

- GIVEN an equality index safely narrows a Join
- WHEN only the matching bucket is inspected
- THEN only actual index construction and candidate inspection work consumes
  the execution budget
- AND selected candidates still evaluate the original predicates

### Requirement: persistent network state must be bounded before exposure

A future public persistent runtime SHALL NOT be exposed until caller-controlled
limits bound aggregate live node entries, partial bindings, quantified frontier
records, and pending Hits.

#### Scenario: repeated inserts accumulate node state

- GIVEN a persistent runtime receives valid inserts over time
- WHEN aggregate live network state reaches its configured boundary
- THEN the next state-growing operation fails explicitly
- AND the runtime does not silently evict valid matches
