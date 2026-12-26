## ADDED Requirements

### Requirement: Facts decode only from named objects

A Fact SHALL require a named object with string `type` and `id`, a present
`data` value and no extra or repeated fields. The wire record SHALL reject
positional arrays on every path. Decoding SHALL retain literal marker keys,
nested arrays and supported numeric precision. Engine admission SHALL still
own identity and data object validation.

#### Scenario: Positional record in a collection

- **WHEN** a positional array has the same fields as a Fact in Rust order
- **THEN** decoding it directly or as an element of a fact list or decision fails at the record

#### Scenario: Named business data

- **WHEN** a named record has nested arrays of numbers and literal numeric marker objects
- **THEN** text and intact structured JSON preserve the same business values
- **AND** duplicate decoded keys are rejected when reading text
