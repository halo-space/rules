## ADDED Requirements

### Requirement: Join miss measurement

Host measurements SHALL isolate allocations, peak live heap growth and
elapsed time of joins with missed index buckets and unused variables.

#### Scenario: Repeated empty buckets

- **WHEN** 1,024 prefixes probe one candidate with no matching keys
- **THEN** increasing unused variable declarations from zero to 128 adds no per-prefix slot allocations
- **AND** the matcher records exactly 1,025 candidate visits
- **AND** the comparison includes successful lookups, wide prefixes and ordered scan controls
