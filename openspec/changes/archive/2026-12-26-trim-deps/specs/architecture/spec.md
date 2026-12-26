## ADDED Requirements

### Requirement: Dependencies follow build roles

The two libraries SHALL keep benchmarking, timer-runtime and test-executor
dependencies outside normal builds. Tracing SHALL remain opt-in and its adapter
SHALL work without the tracing attribute macros. The workspace SHALL keep the
consumer and resource measurement projects independently buildable and outside
the set of published packages.

#### Scenario: A library is built without development targets

- **WHEN** the host resolves the default rules or Flow library
- **THEN** the normal and build edges contain no benchmark harness, host executor or optional tracing adapter dependencies
- **AND** enabling the rules tracing feature adds event support without requiring the attribute macro crate

#### Scenario: A maintainer verifies development and host targets

- **WHEN** the workspace tests, benchmarks and independent host tools run
- **THEN** benchmark timing and cancellation checks work with the intended features
- **AND** the independent clients still resolve the expected packages and resource report schema
