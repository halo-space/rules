# Spec: Numeric Equality Lookup M9.3.3

## ADDED Requirements

### Requirement: numeric lookup preserves expression equality semantics

An eligible equality Join over homogeneous numeric values SHALL use canonical
lookup keys whose equivalence is exactly compatible with expression numeric
equality.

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

### Requirement: numeric lookup failure preserves ordered fallback

Numeric lookup SHALL be an optional narrowing hint and SHALL fall back to the
original candidate sequence whenever key construction or homogeneous key-kind
validation cannot preserve expression behavior.

#### Scenario: mixed string and number candidates

- GIVEN candidate direct-path values containing both strings and numbers
- WHEN the equality Join is matched
- THEN matcher uses normal ordered expression evaluation
- AND existing strict cross-type equality errors are preserved

### Requirement: numeric lookup preserves order and execution ownership

Numeric lookup SHALL preserve partial-binding, candidate, Hit, and action order,
and its fact-dependent keys and buckets SHALL remain local to one execution.

#### Scenario: multiple numeric keys and candidates

- GIVEN multiple previous bindings and numeric candidate keys in interleaved
  input order
- WHEN the equality Join is matched
- THEN Hits remain ordered by previous binding expansion and candidate input
  order

#### Scenario: repeated numeric lookup execution

- GIVEN one Engine executing two different numeric fact sets
- WHEN an indexed numeric Join is matched in each execution
- THEN each result contains only candidates from its own execution
