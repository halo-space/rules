## ADDED Requirements

### Requirement: Error snapshot objects use closed field sets

Rules and Flow error snapshots SHALL accept only named JSON objects with declared fields and SHALL reject unknown and duplicate names, including in rule locations, nested rule sources, join records and join input details. The unversioned snapshot SHALL treat unsupported additions and spelling mistakes identically. The host MAY wrap the snapshot with separate version or extension fields. Readers MUST support a new framework field before producers send it.

#### Scenario: An optional field is misspelled

- **WHEN** a sender supplies `ruleID`, `sourcee` or an undeclared addition instead of or alongside a known key
- **THEN** decoding fails at the unknown field even if the remaining record would be valid

#### Scenario: A source contains an invalid location

- **WHEN** a Flow snapshot contains an unknown key inside `source.location`
- **THEN** a path-aware reader identifies the nested offending key and does not drop the rule source

#### Scenario: Join details arrive in either order

- **WHEN** a join record contains `type` and `data` in either order
- **THEN** the input variant requires a named node and step object and the missing variant requires an ordered array of node names
- **AND** extra fields, incorrect shapes and invalid elements fail with nested diagnostics

#### Scenario: An older sender omits optional context

- **WHEN** a snapshot omits optional fields such as the Flow path or supplies null for them
- **THEN** it remains readable and serialization preserves the existing field order, null and omission conventions
- **AND** valid Flow snapshots retain the node, step, outer path, rule source, rule path and phase-specific location independently
