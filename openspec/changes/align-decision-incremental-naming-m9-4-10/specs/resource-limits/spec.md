## MODIFIED Requirements

### Requirement: live incremental state is independently bounded

The internal incremental matcher SHALL enforce caller-controlled aggregate
limits for live evaluation records, quantified frontier records, and reverse-
dependency links through `max_evaluations`, `max_frontiers`, and
`max_dependencies`.

#### Scenario: one evaluation exceeds the boundary

- **WHEN** live evaluation state is at `max_evaluations`
- **AND** an operation needs one additional evaluation record
- **THEN** it fails with `ResourceLimitExceeded`
- **AND** the diagnostic names evaluations without Network terminology
