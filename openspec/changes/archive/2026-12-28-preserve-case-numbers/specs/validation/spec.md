## ADDED Requirements

### Requirement: Exact JSON integers in case files

The standalone case runner SHALL preserve JSON integer digits beyond the native integer range when reading rule definitions, facts, fixed stub responses and expectations. All commands SHALL use the same numeric mode as the standalone table importer. This MUST NOT change the default features of the two libraries.

#### Scenario: Distinct output identifiers

- **WHEN** an expected event contains `18446744073709551617` and the actual value is `18446744073709551616`
- **THEN** the assertion fails with the original nested field path and distinct value previews
- **AND** replaying versions differing only by those values reports a change and exits with status 1

#### Scenario: Facts and stubs reach the engine intact

- **WHEN** an order value is exactly one above a fixed integer threshold beyond `u64::MAX`
- **THEN** the greater-than condition matches in the case and coverage runners
- **AND** an equal value does not satisfy that condition

#### Scenario: Identical output and literal keys

- **WHEN** the imported rule and a hand-written rule emit the same large integer and an object with a literal `$serde_json::private::Number` key
- **THEN** replay succeeds without differences
- **AND** a numeric value remains distinct from a quoted string and from the object
