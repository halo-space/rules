## ADDED Requirements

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
