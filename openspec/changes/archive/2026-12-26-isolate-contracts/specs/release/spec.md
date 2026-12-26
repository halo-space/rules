## ADDED Requirements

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
