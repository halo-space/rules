## ADDED Requirements

### Requirement: lifecycle baselines use bulk load and affected paths

Criterion lifecycle scenarios SHALL construct cold Network state through batch
load and SHALL measure update/retract after fixture construction outside the
timed interval.

#### Scenario: cold and mutation baselines run

- **WHEN** lifecycle Criterion is executed
- **THEN** it records cold scan, cold bulk Network, affected update, affected retract, and scan recomputation
- **AND** no scenario uses whole-State clone or global `rebuild()`

### Requirement: unrelated Fact scaling is measured

The benchmark suite SHALL include a mutation scenario where affected path size
is constant and unrelated Fact count increases.

#### Scenario: unrelated Facts increase

- **WHEN** the same order update runs with increasing unrelated Facts
- **THEN** Criterion reports the mutation series separately
- **AND** the result can reveal accidental all-live-handle traversal

### Requirement: measurements gate the next matcher decision

Documented M9.4.8 results SHALL determine whether the next change adds
persistent path-local lookup or proposes production replacement.

#### Scenario: affected mutation remains slower than scan recomputation

- **WHEN** the recorded affected-path mutation cost still fails production review
- **THEN** `Engine::execute` remains on scan
- **AND** the documented bottleneck selects the next bounded optimization
