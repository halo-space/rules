## ADDED Requirements

### Requirement: Decision input follows the rules record contract

A decision node SHALL use the same named Fact record contract as direct
decoding, preserving payload paths, failure order and the cause boundary.

#### Scenario: A later malformed record

- **WHEN** a previous record has a semantic issue but a later entry is positional
- **THEN** the message fails at that entry with InvalidMessage before rule execution and without a rule cause

#### Scenario: Named record reaches admission

- **WHEN** all required fields exist and data is an array
- **THEN** the node reports ComponentExecution at the payload data field
- **AND** its source remains the original InvalidFact at the corresponding facts data field
