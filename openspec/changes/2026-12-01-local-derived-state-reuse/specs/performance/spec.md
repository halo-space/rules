## ADDED Requirements

### Requirement: lifecycle benchmarks report local propagation

Lifecycle benchmarks SHALL compare local insert, update, and retract against
the existing scan recomputation for multiple Fact scales. The results SHALL
separate affected-path work from unrelated Facts and paths.

#### Scenario: unchanged prefixes are reused

- **WHEN** one Fact changes in a multi-prefix joined path
- **THEN** the benchmark reports the mutation cost without rebuilding every
  stored candidate evaluation
- **AND** the result is recorded before production matcher review
