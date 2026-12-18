# performance Specification

## Purpose

Define reproducible matcher performance baselines and the benchmark timing and
fixture boundaries used to compare optimizations.

## Requirements
### Requirement: benchmarks measure reusable Engine execution

Matcher benchmarks SHALL measure `Engine::execute` with a precompiled Engine and
SHALL exclude rule compilation and fact fixture cloning from timed iterations.

#### Scenario: one benchmark iteration

- GIVEN a precompiled Engine and prebuilt facts
- WHEN Criterion prepares and times one iteration
- THEN fact cloning occurs in batch setup
- AND the timed routine executes the Engine and consumes its Decision

### Requirement: benchmarks cover stable candidate scales

Matcher benchmark groups SHALL cover 100, 1,000, and 10,000 candidate facts and
SHALL report candidate throughput.

#### Scenario: benchmark parameterization

- GIVEN one matcher scenario
- WHEN its Criterion group is registered
- THEN it contains benchmark IDs for 100, 1,000, and 10,000 candidates

### Requirement: benchmarks cover Alpha filtering

The benchmark suite SHALL include a current-binding-only Alpha condition with a
deterministic mix of matching and non-matching facts.

#### Scenario: half of candidates match

- GIVEN alternating active and inactive order facts
- WHEN the Alpha benchmark executes
- THEN each scale exercises a linear candidate filter

### Requirement: benchmarks compare indexed and fallback Joins

The benchmark suite SHALL include supported string lookup, supported numeric
lookup, deliberately ineligible numeric fallback, and comparable composite
versus single-component equality lookup scenarios.

#### Scenario: supported string keys

- GIVEN string user and order identifiers
- WHEN the indexed-string Join benchmark executes
- THEN the M9.3 Beta lookup path is eligible

#### Scenario: supported numeric keys

- GIVEN numeric user and order business keys
- AND the direct-path equality is the first ordered predicate
- WHEN the indexed-number Join benchmark executes
- THEN the M9.3.3 numeric lookup path is eligible

#### Scenario: deliberately ineligible numeric lookup

- GIVEN the same numeric fixtures and residual condition as indexed-number
- AND a harmless Alpha predicate appears before the equality Join
- WHEN the fallback-number benchmark executes
- THEN current lookup extraction is ineligible
- AND matcher uses ordered candidate scanning with the same business Hits

#### Scenario: composite versus single-component lookup

- GIVEN identical multi-tenant facts and expected Hits
- WHEN indexed-composite and indexed-single-component benchmarks execute
- THEN the composite case indexes both tenant and user key
- AND the single-component case indexes tenant only before evaluating residual
  predicates

### Requirement: benchmarks cover quantified full scans

The benchmark suite SHALL include `exists` and `not` conditions whose fixture
ordering forces all candidates to be inspected.

#### Scenario: exists match is last

- GIVEN only the final signal satisfies the Alpha condition
- WHEN `exists` executes
- THEN it scans through the full candidate sequence before matching

#### Scenario: not has no match

- GIVEN no signal satisfies the Alpha condition
- WHEN `not` executes
- THEN it scans the full candidate sequence before preserving the binding

### Requirement: performance instrumentation does not change runtime contracts

Benchmark support SHALL NOT add performance counters to Decision, Fact, Engine,
Memory, or the public API.

#### Scenario: normal library consumer

- GIVEN the benchmark feature is not being run
- WHEN a consumer builds and executes rules
- THEN production behavior and dependencies remain unchanged

### Requirement: plan cost measurement

Benchmarks SHALL cover construction, one execution of a prepared plan and repeated execution for rules with dependent payloads and a flow with multiple routes.

#### Scenario: compare the same workloads

- **WHEN** the benchmarks run before and after preparation changes
- **THEN** results record the workload and timing boundaries separately

### Requirement: Incremental evaluation gate

The project SHALL compare selected rule bindings and errors against scan after repeated mutations and measure cold and warm costs with the same match-only output. Public exposure SHALL require documented evidence and supported semantics.

#### Scenario: Evaluate the internal backend

- **WHEN** an order workload is replayed
- **THEN** the evaluation documents the workload, observed costs, correctness coverage and decision on public exposure

### Requirement: Comparable runtime cost measurements

The project SHALL record reproducible compilation times with unused declarations, fact slot storage, cache latency and lock waits at varying hit rates and concurrency, and a mixed-duration branch comparison with peak pending output.

#### Scenario: Early admission can expose side effects

- **WHEN** a sliding window can start more work before an earlier failure is known
- **THEN** the runner retains the group admission contract and the comparison documents the difference
