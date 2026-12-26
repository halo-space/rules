## ADDED Requirements

### Requirement: Rule definitions require named records

The compiler SHALL require a JSON object at the definition root and for each entry of `payloads`, `rules`, `vars`, `when` and `then`. It SHALL reject a positional array even when all values match Rust field order. This check SHALL precede static payload evaluation and SHALL NOT restrict arrays in business values.

#### Scenario: Invalid rule record

- **WHEN** the root or any record is a non-object
- **THEN** compilation and validation fail with `InvalidSchema` at `$` or the exact record path in the compile phase
- **AND** text, owned values, cached compilation and serialized errors preserve that path and the enclosing named rule ID when available
- **AND** no failed plan is cached

#### Scenario: Disabled rule with a positional pattern

- **WHEN** a disabled rule contains an array in place of its second pattern
- **THEN** the error identifies `rules[i].when[1]` using the original rule index and no positional field suffix

#### Scenario: Nested business arrays

- **WHEN** a valid declaration contains an array as its value or a template contains nested arrays
- **THEN** those values retain their existing semantics
- **AND** an unknown tag in an action object still reports the action type field
