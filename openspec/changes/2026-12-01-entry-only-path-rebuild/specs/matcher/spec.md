## ADDED Requirements

### Requirement: complete path rebuild propagates from the entry

When rebuilding a complete affected path, the incremental matcher SHALL start
entry propagation at Pattern position zero and SHALL derive later Pattern state
through the existing ordered walk. It MUST NOT start a second complete walk for
each later Pattern position.

#### Scenario: a multi-Pattern path is rebuilt

- **GIVEN** a path with multiple `one`, `exists`, or `not` Patterns
- **WHEN** the path is loaded or rebuilt after a lifecycle mutation
- **THEN** all settled evaluations, frontiers, dependencies, and Hits match the
  scan oracle
- **AND** each path entry is started once from Pattern position zero

#### Scenario: a leading not path has no Facts

- **WHEN** a path begins with one or more `not` Patterns and its candidate set is
  empty
- **THEN** leading frontiers and downstream empty-prefix state are still seeded
- **AND** the path produces the same result as the scan matcher

### Requirement: rebuild deduplication preserves limits and errors

Entry-only path rebuild SHALL preserve candidate visit accounting, binding and
live-state limits, strict expression error precedence, quantified witness order,
and transactional rollback behavior.

#### Scenario: rebuild reaches a resource boundary

- **WHEN** entry-only propagation exceeds a configured limit
- **THEN** the same typed resource error is returned
- **AND** the prior Memory, lookup buckets, and derived records remain intact
