## ADDED Requirements

### Requirement: Facts own bounded cleanup

A `Fact` SHALL release its JSON data with bounded call stack use regardless of
construction method, validation or engine ownership. Dropping a batch SHALL NOT
request or convert additional items for cleanup. The engine SHALL retain the
existing admission order and indexed errors.

#### Scenario: Borrowed fact outlives a rejected check

- **WHEN** a borrowed fact with an excessively deep data object fails preflight
- **THEN** its data remains untouched until the owner releases the fact
- **AND** automatic destruction completes without stack overflow

#### Scenario: A batch ends before a deeply nested item

- **WHEN** an owned check or execution batch is dropped unopened, after a requested prefix or on the first error
- **THEN** already constructed facts in the unused tail are safely released without requesting further items
- **AND** an earlier error keeps its original code and path

#### Scenario: Host takes the original fields

- **WHEN** a consumer calls `Fact::into_parts`
- **THEN** the type, identity and JSON value are moved in that order without copies
- **AND** the caller owns the returned value and the serialized fact format remains unchanged
