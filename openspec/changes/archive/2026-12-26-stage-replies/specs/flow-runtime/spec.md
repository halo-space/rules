## ADDED Requirements

### Requirement: Parallel staging accounts for whole replies

The runner SHALL settle admitted calls before returning a group staging
failure. It SHALL count each wholly valid reply once, including all messages
in an emission, independently of completion order. A rejected message SHALL
exclude the entire reply. A confirmed group overflow SHALL prevent dispatch
and take precedence at the group's first node and step with the configured
maximum and the full valid total, capped at the largest representable count.

#### Scenario: A later message invalidates a large emission

- **WHEN** a valid prefix exceeds the group allowance but a later message in that reply violates a message limit
- **THEN** the prefix contributes no staged bytes and the original individual error participates in normal logical order

#### Scenario: A confirmed failure still drains the group

- **WHEN** valid replies exceed the group allowance and further peers complete or fail
- **THEN** remaining valid replies contribute to the exact diagnostic and invalid replies contribute nothing
- **AND** no result is dispatched and unchecked payloads and metadata are released safely

#### Scenario: Exact fit

- **WHEN** the staged bytes equal the maximum
- **THEN** dispatch proceeds in logical order under the independent retained budget
