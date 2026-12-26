## ADDED Requirements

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
