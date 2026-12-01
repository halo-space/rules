## ADDED Requirements

### Requirement: entry-only propagation is benchmarked

Lifecycle benchmarks SHALL compare cold load and affected update/retract after
complete paths stop starting duplicate later-Pattern walks. The results SHALL
be recorded with the existing scan recomputation and unrelated-path scenarios.

#### Scenario: repeated Pattern entry work is removed

- **WHEN** the same multi-Pattern path is loaded and mutated at multiple Fact
  scales
- **THEN** the benchmark reports the affected-path cost separately
- **AND** the result determines whether another propagation optimization is
  needed before production matcher review
