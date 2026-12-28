## ADDED Requirements

### Requirement: Validate assignment headers before importing data rows

The table importer SHALL validate every assignment target in source column order after parsing the complete header and before processing any data row. The rule compiler SHALL provide standalone target validation sharing the normal writable path grammar and compile limits.

#### Scenario: An invalid declaration has no generated action

- **WHEN** an assignment target is malformed, read-only, optional, unbound, bound only by exists or not, or exceeds its expression budget
- **THEN** both rule and map output fail with no partial output, row 1 and the original one-based column, even when the cells are blank
- **AND** the error retains the compiler cause without a synthetic rule ID or generated action path

#### Scenario: Valid declarations and compacted action indices

- **WHEN** a target refers to a later one-mode binding or action columns repeat
- **THEN** valid empty cells produce no action, consume no action count and keep their original header positions
- **AND** emitted actions and map cells retain source order and invalid value expressions point to the original data cell and generated value path

#### Scenario: Standalone checks have no data or rule context

- **WHEN** a host checks one target against named fact modes
- **THEN** only one-mode bindings can be written, the path must identify a writable business field and no rule is executed
- **AND** declaration uniqueness, schema-specific fields, value expressions and action counts remain the responsibility of full rule validation
