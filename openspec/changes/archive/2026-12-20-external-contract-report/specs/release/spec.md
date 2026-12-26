## ADDED Requirements

### Requirement: External contract checks are grouped by version

The repository SHALL provide a versioned machine-readable report that records
the exact `halo-rules` and `halo-flows` versions, declared minimum Rust version,
contract source and separate results for public API, JSON fields and error
envelopes.

#### Scenario: A release candidate is checked

- **WHEN** the host runs the external contract report
- **THEN** it runs independent consumer tests for each contract area
- **AND** the report identifies the package versions and test counts
- **AND** the report is emitted only after every area passes

### Requirement: Published and local candidates use explicit sources

The contract runner SHALL distinguish local path consumers from exact registry
consumers. It SHALL fail when an exact registry version cannot be resolved and
SHALL not silently substitute a different package version.

#### Scenario: A registry package is stale or absent

- **WHEN** the requested exact version cannot be resolved
- **THEN** the registry report exits non-zero with the package and version
- **AND** it does not report a passing contract
