## ADDED Requirements

### Requirement: Variable reset work follows initialized sources

Candidate changes SHALL reset only initialized source slots. Reset work SHALL
be independent of unused declarations, without an additional heap allocation
per switch. Measurements SHALL separate reset timing from full join timing
and allocator instrumentation.

#### Scenario: Many declared sources and a sparse read set

- **WHEN** a condition reads one variable out of many and then changes candidate
- **THEN** only that initialized result requires removal
- **AND** a fully skipped condition leaves no results to clear
