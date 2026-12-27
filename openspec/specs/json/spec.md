# json Specification

## Purpose
Define how rule and Flow definitions and runtime records preserve JSON types, keys and numeric precision across text and structured inputs.

## Requirements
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

### Requirement: Bounded JSON transmission

The rules crate SHALL provide `json::encode` to borrow a serializable record
and return compact bytes only when the complete document fits the caller's
byte ceiling and the default decoder's 127-container limit. Encoding SHALL
preserve the ordinary compact wire representation of runtime records.

#### Scenario: Envelope and data reach the ceiling together

- **WHEN** objects and arrays along a path including all outer records total exactly 127
- **THEN** encoding succeeds at the exact compact byte limit and ordinary typed decoding restores the record
- **AND** one additional wrapper fails with the JSON depth limit before a partial result can be sent

#### Scenario: A byte limit stops the encoder first

- **WHEN** a write would exceed the caller's byte ceiling before the excessive container is reached
- **THEN** encoding returns the JSON bytes limit without returning partial bytes

#### Scenario: Literal content and opaque fragments

- **WHEN** keys or strings contain braces, quotes or brackets
- **THEN** they add no container depth and supported numeric precision is preserved
- **AND** opaque raw JSON fragments cannot bypass structural checks

### Requirement: Unique binding names in decision records

The decoder SHALL reject the second occurrence of a decoded binding name
in each `Matched.bindings` or `Command.bindings` object before reading its
value. This SHALL apply to standalone records and nested decisions. Valid
output SHALL retain the existing record field order, sorted binding names
and fact reference field order.

#### Scenario: Escaped duplicate in a nested record

- **WHEN** a binding name and an escaped spelling of the same name occur in one object
- **THEN** decoding fails on the repeated name even if its value is identical or malformed
- **AND** path-aware decoding retains the enclosing field, record index, bindings field and decoded name

#### Scenario: A previous reference fails first

- **WHEN** a reference has an invalid field before a later repeated name
- **THEN** decoding reports the original invalid field and input position

#### Scenario: Independent names and records

- **WHEN** different names reference one fact or the same name is used in separate records
- **THEN** decoding succeeds and serialization keeps the existing byte order for valid records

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
