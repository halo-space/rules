## ADDED Requirements

### Requirement: Join lookup respects runtime value limits

A Join lookup SHALL skip a comparison only if both scalar operands and its
false result fit the active expression value limits. It SHALL check the
original encoded values, including identity strings, before narrowing.
An unsafe candidate SHALL cause ordered fallback for the stage. An unsafe
previous value SHALL cause ordered fallback for its binding. Speculative
checks SHALL NOT report evaluation errors, execute callbacks or change
predicate or operand order.

#### Scenario: Unequal over-budget keys

- **WHEN** either side of an indexed equality is too large to read and the keys differ
- **THEN** the reached expression reports the same limit, rule and location as ordered evaluation

#### Scenario: False does not fit

- **WHEN** two distinct small numbers fit in four bytes but their comparison produces false
- **THEN** the evaluator reports the five-byte result even if a lookup could exclude the pair

#### Scenario: A later key is not read

- **WHEN** an earlier equality is false and a later component would exceed the value limit
- **THEN** the skipped component produces no error
- **AND** the first error actually reached in ordered evaluation is preserved

#### Scenario: Visits include lookup work before fallback

- **WHEN** an index cannot be used after inspecting candidates
- **THEN** construction visits remain charged and subsequent ordered candidate visits share the same ceiling
- **AND** key safety checks do not add independent matcher visits
