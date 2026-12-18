## ADDED Requirements

### Requirement: Structured rule definitions

An Engine or Compiler SHALL accept an owned JSON value, enforce the compact rule byte limit before compiling expressions and use the same normalization, validation and error paths as the corresponding compact JSON text. The text entry SHALL retain raw byte and duplicate-key validation.

#### Scenario: Invalid rule reference

- **WHEN** equivalent structured and textual rules refer to an unknown binding
- **THEN** the same rule identifier, error code and source path are reported

#### Scenario: Structured rule budget

- **WHEN** a compact definition fits exactly, or exceeds the byte limit by one byte
- **THEN** both input forms accept the boundary or reject the excess before preparing payloads
