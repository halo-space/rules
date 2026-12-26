## ADDED Requirements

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
