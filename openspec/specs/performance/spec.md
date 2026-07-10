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
- AND the timed routine executes the Engine and consumes its Output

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

The benchmark suite SHALL include equivalent multi-fact equality joins where one
uses supported lookup keys and one intentionally uses unsupported lookup keys.

#### Scenario: supported string keys

- GIVEN string user and order identifiers
- WHEN the indexed Join benchmark executes
- THEN the M9.3 Beta lookup path is eligible

#### Scenario: unsupported numeric keys

- GIVEN numeric user and order business keys
- WHEN the fallback Join benchmark executes
- THEN matcher uses ordered candidate scanning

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

Benchmark support SHALL NOT add performance counters to Output, Fact, Engine,
Memory, or the public API.

#### Scenario: normal library consumer

- GIVEN the benchmark feature is not being run
- WHEN a consumer builds and executes rules
- THEN production behavior and dependencies remain unchanged
