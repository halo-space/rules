## ADDED Requirements

### Requirement: Current documentation and historical evidence

The documentation index SHALL direct readers to one maintained reference for
each contract. Runtime internals SHALL cross-reference public contracts and
host responsibilities. The project SHALL distinguish workspace behavior from
released examples and label historical designs, proposals and measurements
separately from supported usage.

#### Scenario: A reader finds an earlier plan

- **WHEN** a reader opens a superseded design or unimplemented proposal
- **THEN** it identifies its historical status and links to the current scope
- **AND** a reader can locate the corresponding current contract from the index

#### Scenario: Work continues across review rounds

- **WHEN** a previous issue is carried into the active review
- **THEN** the historical record preserves its original identifier and evidence
- **AND** only the current issue list tracks remaining work
