## ADDED Requirements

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
