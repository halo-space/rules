# json Specification

## Purpose
Define how rule and Flow definitions preserve JSON types, keys and numeric precision across text and structured inputs.

## Requirements
### Requirement: JSON has one public decoding boundary

The rules crate SHALL expose `json::decode` as the single public JSON utility.
It SHALL accept text and owned JSON values through `json::Source`, reject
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

### Requirement: Text admission borrows before checking length

`json::Source` SHALL borrow `&str` and `&String` without copying the original
document, take ownership of `String` without cloning, and preserve the owned
`Value` path. JSON, rule and Flow entry points SHALL reject excess UTF-8 bytes
before decoding or allocating storage proportional to the document. Retained
outputs and errors SHALL be independent of the input lifetime.

#### Scenario: A multibyte string is exactly at the limit

- **WHEN** the raw UTF-8 length equals the limit
- **THEN** decoding proceeds with normal duplicate, depth and compact size checks

#### Scenario: An excessive document contains a repeated key

- **WHEN** a borrowed document exceeds the raw limit and contains a duplicate key
- **THEN** the byte limit error precedes the duplicate and has the same location and diagnostic as the owned string

#### Scenario: The host releases its text

- **WHEN** the host drops or changes a source string after a successful build
- **THEN** the decoded value, engine, cached plan and runner remain usable
