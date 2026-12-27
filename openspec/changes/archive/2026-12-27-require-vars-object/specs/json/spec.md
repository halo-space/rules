## ADDED Requirements

### Requirement: Flow variables require a named envelope

Vars SHALL decode only from an object containing exactly one variables member
whose value is an object. Unknown and repeated outer keys and positional arrays
SHALL fail, including inside a host record. Within the variable map arbitrary
business names and JSON values SHALL remain valid. Existing duplicate-key
diagnostics, numeric precision, literal keys and compact serialization order
SHALL be preserved.

#### Scenario: Misplaced variable

- **WHEN** a tenant key appears beside variables
- **THEN** decoding fails at the unexpected member for a path-aware reader
- **AND** the same name is valid inside variables

#### Scenario: Business objects and repeated names

- **WHEN** a variable is named variables or uses a literal number marker
- **THEN** its value survives a round trip with the active JSON features
- **AND** a name repeated after unescaping still fails before reading its second value

#### Scenario: Envelope and local admission have separate budgets

- **WHEN** a host decodes an intact variable map and submits it to the runner
- **THEN** local depth is checked per value before charging the compact map
- **AND** the empty map costs zero bytes and the outer envelope is excluded from local billing
- **AND** the text transport limit still counts both outer containers
