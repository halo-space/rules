## ADDED Requirements

### Requirement: Minimum Rust evidence comes from the current consumer run

Each contract report SHALL record the declared versions, their numeric
maximum, the actual consumer compiler release, the version comparison and
whether that release passed the external contracts at the minimum. Only
executed contract areas SHALL be counted as tests.

#### Scenario: Newer Rust satisfies the lower bound

- **WHEN** an external consumer passes on a newer compiler
- **THEN** the report SHALL indicate `above` and `minimum_run` SHALL be `not_run`
- **AND** the report SHALL NOT include a passing zero-test minimum check

#### Scenario: The exact minimum passes

- **WHEN** all requested consumer checks pass on the exact declared minimum release
- **THEN** the report SHALL indicate `equal` and `minimum_run` SHALL be `passed`
- **AND** it SHALL not claim a workspace test result

#### Scenario: A compiler cannot establish the requested evidence

- **WHEN** the compiler is unidentifiable, below the minimum, or different from the release required by the minimum CI job
- **THEN** the command SHALL fail and leave no successful report, including a stale report
- **AND** a prerelease suffix SHALL NOT be discarded to claim an exact release

#### Scenario: The selected compiler matches but a contract fails

- **WHEN** an area is empty or a required consumer check fails on the exact release
- **THEN** the command SHALL fail without emitting a passing minimum result
