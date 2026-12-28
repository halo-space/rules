## MODIFIED Requirements

### Requirement: Dependencies follow build roles

Both libraries SHALL keep benchmark harnesses, host async runtimes and test
executors outside normal builds. Flow MAY use a runtime-independent timer
for deadline wakes. Tracing SHALL remain opt-in and its adapter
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

## ADDED Requirements

### Requirement: Executor-independent Flow deadlines

Flow SHALL obtain deadline wakes independently of the host's async executor.
An invocation SHALL register a timer only for a suspended call with a deadline.
The host SHALL remain responsible for polling, blocking operations,
per-operation I/O timeouts and external effects.

#### Scenario: A minimal executor drives a timed run

- **WHEN** a host uses an executor without an installed timer runtime
- **THEN** pending calls receive deadline wakes without creating a worker per call or spawning component tasks
- **AND** a deadline cannot preempt a synchronous poll or undo an external effect
