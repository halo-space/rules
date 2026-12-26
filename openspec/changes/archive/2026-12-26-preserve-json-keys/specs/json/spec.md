## ADDED Requirements

### Requirement: Literal JSON keys preserve their object identity

The shared decoder SHALL preserve literal member names, including `"$serde_json::private::Number"`, as object keys regardless of their position, escaping, value type or enabled precision and key-order features. It SHALL distinguish them from genuine numeric tokens and apply duplicate, size, ordering and depth checks to the actual JSON data.

#### Scenario: A number-like object appears beside a real number

- **WHEN** equivalent text and an intact owned value contain a nested object with the literal number key and a numeric token
- **THEN** both decoded results retain the object and its string content, and the numeric token remains a number with the precision available to the host
- **AND** a sibling field or a nonnumeric string does not make the object invalid

#### Scenario: An escaped key repeats

- **WHEN** a literal key and an escaped spelling decode to the same member name in one object
- **THEN** the text is rejected as a duplicate before the second value is used
- **AND** the original text size check still precedes parsing
