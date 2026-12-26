## ADDED Requirements

### Requirement: Decision Fact input shape

A decision SHALL decode the current message payload as an array of named
Fact objects in input order before invoking the rule engine or constructing
a rule observer. Each object SHALL contain string `type` and `id` fields and
a `data` value. These required fields SHALL be checked in that order before
unexpected fields, which SHALL be diagnosed in lexical order. Data object
validation and identity checks SHALL remain rule engine responsibilities.

#### Scenario: Non-array input or malformed element

- **WHEN** the payload is not an array or one element is not an object, including a positional array
- **THEN** the node returns InvalidMessage at `payload` or the zero-based `payload[i]` respectively
- **AND** no rule cause or result route is produced

#### Scenario: Missing or ill-typed field

- **WHEN** the second Fact lacks `id` or supplies a non-string `id`
- **THEN** the node reports InvalidMessage at `payload[1].id` before starting any rule work
- **AND** a later valid batch item can still succeed

#### Scenario: Unexpected keys

- **WHEN** the second Fact has an extra key named `bad.key`
- **THEN** the error path is `payload[1]["bad.key"]` with the key represented as a single JSON string

#### Scenario: Valid inputs

- **WHEN** a payload is an empty array or contains valid facts with arbitrary object data
- **THEN** the usual decision, route and message metadata are preserved
