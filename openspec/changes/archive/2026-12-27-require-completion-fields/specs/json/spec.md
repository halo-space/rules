## ADDED Requirements

### Requirement: Flow completions require variant-specific named fields

A standalone Completion or a completion in Output SHALL be an object. The
complete variant SHALL contain exactly type, node and message. The unhandled
variant SHALL also require route. Fields MAY appear in any order. Unknown
members, repeated decoded names, positional arrays and other tags SHALL fail.
Decoding SHALL retain the existing Message semantics, supported precision and
business keys. Encoding SHALL retain the order type, node, optional route,
message and the existing byte accounting.

#### Scenario: Extra field or positional completion

- **WHEN** a completion contains an extra field or is a positional array
- **THEN** a path-aware reader reports the extra field or the containing record with its output index

#### Scenario: Invalid route value

- **WHEN** an unhandled record has a null, non-string, blank or untrimmed route
- **THEN** decoding fails at the route field even when type follows route
- **AND** a missing route is reported by name on the containing record

#### Scenario: Conflicting fields

- **WHEN** a complete tag and a route occur in one record
- **THEN** the reader rejects the conflict at the second of those fields

#### Scenario: Tag after message

- **WHEN** message precedes type and contains nested arrays, literal number-marker keys and numeric tokens
- **THEN** business values and valid compact output order survive a round trip for both variants
