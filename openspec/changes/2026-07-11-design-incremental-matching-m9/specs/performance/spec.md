# Spec: Incremental Matching Performance Gate M9.4

## ADDED Requirements

### Requirement: incremental matching has stateless and mutation baselines

The implementation SHALL benchmark both fresh stateless loading and localized
Fact mutation before replacing the current matcher.

#### Scenario: cold stateless execution

- GIVEN the same Plan and complete Fact input
- WHEN the scan and incremental matchers execute from empty runtime state
- THEN the benchmark compares end-to-end `Engine::execute` matching cost
- AND excludes Rule IR compilation and fixture construction

#### Scenario: localized update

- GIVEN a large working set and one changed Fact
- WHEN incremental update propagation is benchmarked
- THEN the benchmark records work proportional to affected network paths
- AND compares it with full recomputation of the same settled result

### Requirement: cardinality and selectivity are benchmarked

Benchmarks SHALL cover selective and broad Alpha predicates, indexed and
fallback Joins, and `one`, `exists`, and `not` cardinalities at multiple Fact
scales.

#### Scenario: not witness transition

- GIVEN many candidate Facts and one `not` witness transition
- WHEN update or retract is benchmarked
- THEN the benchmark measures the incremental transition separately from a
  full rule rescan

### Requirement: Phreak techniques require measured justification

Phreak techniques SHALL require measured justification before adoption. Lazy
propagation, dirty segments, segment linking, or rule-oriented scheduling are
deferred until profiling and a follow-up OpenSpec identify the measured
bottleneck and semantic guardrails.

#### Scenario: baseline network is correct but slower on cold execution

- GIVEN differential correctness tests pass
- WHEN benchmarks show material cold-execution regression
- THEN the production matcher is not switched solely because the network is
  Rete-like
- AND optimization or scope is reviewed before replacement
