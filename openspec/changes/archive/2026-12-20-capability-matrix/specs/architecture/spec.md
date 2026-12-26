## ADDED Requirements

### Requirement: Capability documentation has one current source

The repository SHALL maintain one capability matrix that identifies supported
public APIs, host-owned responsibilities and planned capabilities. Architecture
and release documentation SHALL link to that matrix and SHALL not contradict
its current-support entries.

#### Scenario: A consumer checks a published capability

- **WHEN** a consumer reads the release documentation and follows the
  capability matrix
- **THEN** the matrix identifies the owning crate, public entry point and
  supported boundary for that capability

#### Scenario: A maintainer reviews the runtime boundary

- **WHEN** the architecture documentation describes a runtime feature
- **THEN** it agrees with the matrix about whether the feature is supported,
  host-owned or planned

### Requirement: Historical and planned scope stay distinct

The documentation SHALL label historical migration notes separately from the
current capability matrix. It SHALL identify internal experimental facilities
and SHALL not present host-owned persistence, retry, idempotency, messaging,
storage or monitoring as framework capabilities.

#### Scenario: An unsupported feature is evaluated

- **WHEN** a reader looks for DSL, stateful memory, Rete, editor or hot-update
  support
- **THEN** the documentation marks it as planned or outside the core boundary
  without implying that a public API exists
