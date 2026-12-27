## ADDED Requirements

### Requirement: Flow messages require named fields

A Flow Message SHALL decode only from an object containing exactly one
`payload` field and one `metadata` field in either order. Unknown fields,
including private measurements, and positional arrays SHALL be rejected.
This SHALL apply to standalone and embedded messages, for text and intact
structured JSON. Validation SHALL leave the business readers, compact
wire representation, and runtime admission limits unchanged.

#### Scenario: Invalid envelope inside a completion

- **WHEN** a completion carries a message as a positional array or with an extra member
- **THEN** decoding fails at the message or its unknown field, including the enclosing output index for path-aware consumers

#### Scenario: Opaque business values

- **WHEN** the payload is null, a scalar, an array or an object and metadata is an object of arbitrary JSON values
- **THEN** the decoder preserves supported numbers, literal keys, nested arrays and names that would be invalid at the envelope level
- **AND** duplicate business keys after unescaping still fail

#### Scenario: In-place replacement

- **WHEN** a measured message receives a malformed replacement
- **THEN** the original data and measurement remain intact
- **AND** a subsequent valid replacement carries no prior measurement
