## ADDED Requirements

### Requirement: Failed rule explanation

On failure Engine::explain SHALL retain the original execution error and bounded, ordered source positions and counts for reached patterns only. A pattern interrupted during evaluation SHALL have no completed binding count. No Decision or business data SHALL be returned as a partial result.

#### Scenario: Matching aborts

- **WHEN** a reached pattern fails before producing a result
- **THEN** its position is included, later patterns are absent and the error matches ordinary execution

### Requirement: Declared and reached patterns

Stats.patterns SHALL count declarations in enabled rules. Successful explanation SHALL expose the reached count derived from recorded rows.

#### Scenario: First pattern stops matching

- **WHEN** the first pattern of a two-pattern rule rejects every candidate
- **THEN** the declared count is two and the reached count is one
