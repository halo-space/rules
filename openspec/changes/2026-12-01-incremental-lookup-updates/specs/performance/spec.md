## ADDED Requirements

### Requirement: path-local lookup maintenance is benchmarked

Lifecycle benchmarks SHALL compare the current cold and mutation scenarios
after lookup buckets are maintained incrementally. The results SHALL report
affected-path update and retract cost separately from unrelated-path scaling.

#### Scenario: lookup maintenance reduces repeated key extraction

- **WHEN** the same indexed path is updated and retracted at multiple Fact
  scales
- **THEN** the benchmark records the changed-bucket path separately
- **AND** the result is used to decide whether another internal optimization is
  needed before production matcher review
