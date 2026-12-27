## ADDED Requirements

### Requirement: Flow outputs and counters require named fields

Flow Output SHALL decode only from an object with id, stats and completions. Flow Stats SHALL decode only from an object with steps, emits and completions, both alone and inside Output. Each name SHALL occur exactly once. Input fields MAY be reordered. Positional records and unknown fields SHALL fail. The completions array and its nested message data SHALL retain their existing contracts.

#### Scenario: Invalid record at a host boundary

- **WHEN** an output or its counters are supplied as an array
- **THEN** a path-aware reader reports the containing record, including the host field or array index
- **AND** a valid array at the completions field of Output remains accepted

#### Scenario: A misspelled or invalid counter

- **WHEN** a record contains an unknown name or a counter has an incompatible value
- **THEN** the reader identifies the decoded field at its nested path
- **AND** an unknown name fails before reading its value and an earlier error keeps precedence

#### Scenario: Missing and repeated names

- **WHEN** an output or its counters omit a required field or repeat a name after unescaping
- **THEN** decoding fails with the containing path and the field name
- **AND** original text positions remain available

#### Scenario: Output round trip

- **WHEN** a valid output arrives with fields out of order and business keys matching record names
- **THEN** encoding writes id, stats, completions and the counters in steps, emits, completions order
- **AND** completion order, nested diagnostic paths, business values and supported JSON precision are preserved
