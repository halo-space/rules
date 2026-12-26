## ADDED Requirements

### Requirement: Definition consumers retain opaque JSON data

Rule compilation and Flow construction SHALL preserve the type and content of JSON data in declarations, templates, node configuration and embedded rules after normalization. They SHALL NOT reinterpret an object based on a special member name.

#### Scenario: Cached rule uses a literal key

- **WHEN** text, differently ordered text and a structured definition contain the same literal object
- **THEN** direct and cached execution return the same object and use one normalized cache entry
- **AND** replacing the object with the corresponding numeric token produces a distinct entry and result

#### Scenario: A Flow passes configuration to a factory

- **WHEN** a component config contains a literal number-like object or an inline rule uses such an object
- **THEN** the component or embedded rule receives the intact object for both text and value inputs
- **AND** the original schema diagnostics for invalid fields are preserved
