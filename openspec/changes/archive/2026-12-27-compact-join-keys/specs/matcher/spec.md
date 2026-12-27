## MODIFIED Requirements

### Requirement: compiler extracts a leading equality lookup prefix

The compiler SHALL preserve an ordered lookup component for each distinct safely
indexable direct-path Join equality in the maximal leading predicate prefix,
in first-occurrence order. Identity SHALL include both paths and the previous
binding after operand orientation. All original predicates SHALL remain intact.

#### Scenario: two leading direct-path equalities

- GIVEN `order.tenant == user.tenant && order.userKey == user.key`
- WHEN the order condition is compiled
- THEN two lookup components are stored in source order
- AND all original predicates remain in the compiled condition

#### Scenario: non-indexable predicate ends the prefix

- GIVEN one indexable equality followed by a non-indexable predicate and another
  indexable equality
- WHEN the condition is compiled
- THEN only the first equality becomes lookup metadata
- AND extraction does not resume after the non-indexable predicate

#### Scenario: Repeated or reversed pair

- **WHEN** a leading equality repeats, including with its operands reversed
- **THEN** that pair is indexed once while different previous bindings or paths remain distinct
- **AND** evaluation still checks the full original predicate sequence

## ADDED Requirements

### Requirement: Compact composite join buckets

Composite lookup SHALL bound retained bucket storage by the number of
candidates and buckets independently of the number of components and the
lengths of encoded numbers. It SHALL check exact canonical equality on
hash matches without changing logical candidate visits or ordering.

#### Scenario: Collision and interleaved input

- **WHEN** unequal composite keys share a hash and equal candidates are interleaved
- **THEN** each probe returns only the matching handles in original input order
- **AND** a colliding miss consumes no comparison visits

#### Scenario: Fallback after repetition

- **WHEN** a component cannot be safely used for a candidate or prefix
- **THEN** the original stage or row fallback applies with the same construction visits
- **AND** the first reached evaluation or resource error is unchanged
