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
