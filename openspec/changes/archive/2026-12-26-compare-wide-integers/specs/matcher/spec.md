## MODIFIED Requirements

### Requirement: numeric lookup preserves expression equality semantics

An eligible equality Join over homogeneous numeric values SHALL use canonical
lookup keys whose equivalence is exactly compatible with expression numeric
equality. This includes retained integers beyond 64 and 128 bits and mixed
finite floating operands. Key construction SHALL respect the value budget
of the original operand before normalization.

#### Scenario: integer and integral float representations

- GIVEN previous and current direct paths containing equal numeric values
- AND one value is represented as a JSON integer and the other as an integral
  float
- WHEN the equality Join is matched
- THEN both values resolve to the same lookup bucket
- AND the selected candidate still evaluates the original equality predicate

#### Scenario: large integer precision boundary

- GIVEN integer `9007199254740993`
- AND floating value `9007199254740992.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to different keys
- AND the equality Join does not produce a false match

#### Scenario: unsigned integer upper boundary

- GIVEN integer `18446744073709551615`
- AND floating value `18446744073709551616.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to different keys
- AND the equality Join does not produce a false match

#### Scenario: unsigned value at signed boundary

- GIVEN unsigned integer `9223372036854775808`
- AND integral float `9223372036854775808.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to the same key
- AND the equality Join matches them

#### Scenario: Adjacent wide keys

- **WHEN** an indexed equality join receives a retained integer and both that value and its adjacent integer as candidates
- **THEN** only the equal candidate shares its bucket and receives a comparison visit
- **AND** a forced scan and a composite lookup return the same ordered matches

#### Scenario: Unavailable or excessive numeric keys

- **WHEN** an operand cannot be normalized or exceeds its value budget
- **THEN** lookup falls back to ordered evaluation and preserves the first reachable error
