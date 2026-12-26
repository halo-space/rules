# release Specification

## Purpose

Define isolated package verification, external consumer contracts and release checks for both workspace crates.

## Requirements

### Requirement: Package checks use candidate archives

The repository SHALL provide a reproducible package contract command that
verifies the rules archive, creates the Flow archive and tests both archives in
independent consumers with the Flow dependency patched to the local rules
archive.

#### Scenario: A release candidate is checked before publishing

- **WHEN** the host runs the package contract command
- **THEN** both candidate archives are created from the current checkout
- **AND** the packaged README examples compile and run outside the workspace
- **AND** the Flow consumer resolves the candidate `halo-rules` archive

### Requirement: Package failures are visible

The package contract command SHALL fail when archive creation, unpacking,
dependency resolution or a packaged quick start fails. It SHALL not silently
fall back to a previously published package version.

#### Scenario: A candidate API is absent from the archive

- **WHEN** a packaged consumer imports the missing API
- **THEN** the package contract exits non-zero before release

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

### Requirement: Isolated candidate verification

Each candidate verification SHALL create fresh Cargo target and intermediate
build directories separate from the workspace and from those of the external
clients. It SHALL consume only archives created by this invocation and verify
their packaged sources against the checkout.

#### Scenario: Repeated validation of one version

- **WHEN** two candidate checks use the same package versions with Cargo paths pointing at the workspace
- **THEN** each uses fresh directories and the workspace libraries and dependency files remain unchanged
- **AND** stale package output cannot satisfy either check

### Requirement: Shared contract execution

The repository SHALL use one consumer definition and one report implementation
for local, packaged and exact registry contracts. It SHALL verify the resolved
sources and versions, run nonempty contract areas and remove obsolete success
reports if validation fails.

#### Scenario: An earlier report exists

- **WHEN** a consumer fails or resolves a different package source or version
- **THEN** the check exits non-zero and leaves no successful report at the requested path

### Requirement: Independent release checks

CI SHALL run the stable feature matrix, a separate minimum Rust check derived
from both manifests, candidate checks and documented registry examples. A
published release SHALL require the exact registry contract independently.

#### Scenario: Checkout API is ahead of a documented release

- **WHEN** an existing registry README example passes and the exact registry contract fails
- **THEN** the example is reported separately and the exact registry check fails without a local fallback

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

### Requirement: Publication timing does not gate candidate builds

Push and pull request checks SHALL validate local sources, minimum Rust
and packaged candidates without requiring either candidate release to
be available on crates.io. Published GitHub releases and manual post-upload
runs SHALL require the registry examples and exact registry contracts.

#### Scenario: Versions were pushed before either upload

- **WHEN** the versions in the manifests and README pins match but crates.io cannot resolve them
- **THEN** the candidate check SHALL use the two fresh archives for all quick starts and contract areas
- **AND** neither registry-only command SHALL be required by push or pull request validation

#### Scenario: The published example is wrong

- **WHEN** a pinned dependency is stale, refers to a different source or its README example fails
- **THEN** the candidate check SHALL fail before issuing a successful package report

#### Scenario: An upload is missing or stale

- **WHEN** a published release or manual check cannot resolve the requested pair
- **THEN** the registry job SHALL fail without a candidate fallback or a successful registry report

#### Scenario: Both uploads are available

- **WHEN** the registry job verifies a release
- **THEN** it SHALL run both documented registry examples and the exact consumer contract without local patches
- **AND** it SHALL verify package identities, versions, sources and checksums
