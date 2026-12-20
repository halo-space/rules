## ADDED Requirements

### Requirement: Three-part versions

Every published workspace package SHALL use a version in `major.minor.patch` form. Release documentation and package metadata SHALL use the same three-part form.

#### Scenario: Package metadata is checked

- **WHEN** package manifests are inspected
- **THEN** their versions parse as three numeric components
