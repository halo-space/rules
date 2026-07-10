# Spec: Rule IR Runtime Hardening

## ADDED Requirements

### Requirement: invalid conditions cannot become unconditional

The compiler SHALL reject unknown rule fields and missing or empty `when`
arrays.

#### Scenario: misspelled when

- GIVEN a rule containing `whne` instead of `when`
- WHEN `Engine::from_json` is called
- THEN compilation fails with `InvalidSchema`

### Requirement: expression references are validated

The compiler SHALL reject references that are not visible at the expression
location.

#### Scenario: reference to later pattern

- GIVEN the first pattern references a binding introduced by the second pattern
- WHEN `Engine::from_json` is called
- THEN compilation fails with `UnknownPatternReference`

### Requirement: quantified patterns have explicit semantics

The matcher SHALL support `one`, `exists`, and `not` cardinality.

#### Scenario: exists with multiple candidates

- GIVEN multiple facts satisfy an `exists` pattern
- WHEN the engine executes
- THEN the preceding binding set produces one hit

#### Scenario: not without a candidate

- GIVEN no fact satisfies a `not` pattern
- WHEN the engine executes
- THEN the preceding binding set remains matched

### Requirement: action templates compile eagerly

The compiler SHALL parse and validate event payload and invoke args templates
while building the Plan.

#### Scenario: malformed event template

- GIVEN an event payload with an unterminated expression
- WHEN `Engine::from_json` is called
- THEN compilation fails before execution

### Requirement: facts use a strict envelope

The runtime SHALL reject facts with empty identity fields or non-object data.

#### Scenario: scalar fact data

- GIVEN a fact whose data is a number
- WHEN `Engine::execute` is called
- THEN execution fails with `InvalidFact`

### Requirement: numeric comparison preserves integer precision

The expression runtime SHALL compare integer and floating-point JSON numbers
without first converting the integer operand to `f64`.

#### Scenario: integer above exact f64 range

- GIVEN integer `9007199254740993`
- AND floating-point number `9007199254740992.0`
- WHEN the values are compared for equality
- THEN they are not equal

### Requirement: equality rejects different JSON types

The expression runtime SHALL reject equality comparison between different JSON
types rather than applying implicit conversion.

#### Scenario: number compared with string

- GIVEN number `1` and string `"1"`
- WHEN the values are compared for equality
- THEN execution fails with `ExpressionEvaluation`
