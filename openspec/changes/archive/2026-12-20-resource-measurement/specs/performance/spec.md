## ADDED Requirements

### Requirement: Resource measurements stay at the host boundary

The repository SHALL provide a reproducible host-side measurement command that
reports rule and Flow allocation deltas, allocator peak bytes, Flow latency
percentiles and child-process peak RSS. The measurement code SHALL live under
`ci/` and SHALL not add monitoring state to the rules or Flow runtime.

#### Scenario: A host runs the resource report

- **WHEN** the host runs the documented measurement command with the declared
  stable toolchain and release profile
- **THEN** it receives one machine-readable report containing allocation,
  memory and latency fields for the fixed datasets

#### Scenario: Runtime behavior is unchanged

- **WHEN** normal library tests and examples run without the measurement crate
- **THEN** no monitoring counters, observers or sampling hooks are required in
  production APIs

### Requirement: Measurements are bounded and reproducible

The resource benchmark SHALL warm up before measuring, use deterministic input
sizes and cooperative Flow work, state its measured regions and avoid absolute
performance assertions. Percentiles SHALL be calculated from recorded batch
samples, and host RSS SHALL be identified as machine-dependent.

#### Scenario: A consumer compares two runs

- **WHEN** the same toolchain, profile, dataset and host measurement command
  are used twice
- **THEN** the output fields and measurement boundaries are comparable without
  treating small wall-clock differences as failures
