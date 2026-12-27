## ADDED Requirements

### Requirement: Rule results require named fields

Decision, Matched, FactRef, Command, Event, Update and rule Stats SHALL decode
only from objects with the declared wire fields. They SHALL reject positional
arrays and unknown fields for standalone and embedded records, including
references inside binding maps. Decision version MAY be absent or null.
Path-aware readers SHALL retain the containing field, index and binding name
and identify an unknown member. Existing duplicate and type errors SHALL
retain their source location and precedence.

#### Scenario: Invalid second command

- **WHEN** the second command is a positional array or contains an unknown amount field
- **THEN** decoding fails at commands[1] or commands[1].amount respectively for a path-aware reader

#### Scenario: Nested reference

- **WHEN** a matched binding contains a positional fact reference
- **THEN** decoding fails at the named binding including its containing match index

### Requirement: Business data in rule results

Command args and Event payload SHALL be JSON objects. Their members and
Update value SHALL accept arbitrary JSON values. Valid results SHALL retain
the supported numeric precision, literal business keys, duplicate-key checks,
binding order and serialized field order.

#### Scenario: Open business objects

- **WHEN** arguments and payloads contain arrays, wide numbers or keys resembling framework fields or number markers
- **THEN** their values survive decoding and re-encoding with the active JSON features

#### Scenario: Invalid business root

- **WHEN** an argument or payload root is an array, scalar or null
- **THEN** decoding fails at that field while the same value remains valid as an update value
