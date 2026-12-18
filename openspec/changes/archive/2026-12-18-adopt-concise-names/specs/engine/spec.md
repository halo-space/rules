## ADDED Requirements

### Requirement: Decision command and selection fields

`Decision.commands` SHALL contain the ordered command array. `Stats.selected`
SHALL count post-policy matches, `Stats.hits` all hits and `Stats.commands`
emitted commands. JSON SHALL require `commands` and `stats.selected` with
no aliases or defaults for replaced fields.

#### Scenario: One selected hit emits two commands

- **WHEN** a first policy selects one of two hits with two invoke actions
- **THEN** the JSON has two commands, two hits, one selection and a command count of two
- **AND** replacing either required key with its previous name fails deserialization

#### Scenario: Decision budget at the exact serialized length

- **WHEN** a caller sets the limit to the compact size of the renamed decision
- **THEN** that size succeeds and one byte less fails
