## MODIFIED Requirements

### Requirement: JSON has one public decoding boundary

The rules crate SHALL expose `json::decode` as its single bounded document
decoder. The `json::field` Serde callback SHALL only read an individual JSON
field without document admission, sorting or normalization.
`json::decode` SHALL accept text and owned JSON values through `json::Source`, reject
repeated decoded object keys for text, normalize object ordering, enforce
nesting and compact-byte limits, and return `rules::Error` for all failures.
The public `json::parse` and `json::normalize` names SHALL not exist.

#### Scenario: Text and value use the same boundary

- **WHEN** a caller decodes equivalent text and an owned value with the same limit
- **THEN** both results have the same recursively sorted JSON value or the same
  boundary error

#### Scenario: Duplicate source keys are rejected

- **WHEN** text contains two object keys that decode to the same string
- **THEN** `json::decode` returns an invalid JSON error before producing a value

## ADDED Requirements

### Requirement: Runtime records retain literal JSON keys and numbers

Runtime records in both crates SHALL preserve business JSON through Serde text
and intact JSON value round trips. They SHALL distinguish literal number-marker
keys from genuine numeric tokens with the precision supported by the enabled
features. Their serialized names and admission limits SHALL remain unchanged.

#### Scenario: A decision contains adjacent objects and real numbers

- **WHEN** facts, events, updates or commands contain the literal number key and genuine numeric tokens
- **THEN** a round trip of the decision retains each object, its siblings and the numbers, including high-precision tokens when enabled

#### Scenario: A tagged completion carries a message

- **WHEN** a complete or unhandled record contains business objects and precise numbers in its message payload or metadata
- **THEN** the decoded message preserves both kinds of values regardless of the position of the type tag, including within a full output
- **AND** unhandled records still require a valid route

#### Scenario: Variable and metadata maps contain literal keys

- **WHEN** a variable or metadata name equals the number marker or a nested object has an escaped spelling of that name
- **THEN** the literal key and value survive decoding and re-encoding

#### Scenario: A runtime business object repeats a decoded name

- **WHEN** two names in the same business object, metadata map or variable map decode to the same string
- **THEN** text decoding fails instead of silently overwriting a value
