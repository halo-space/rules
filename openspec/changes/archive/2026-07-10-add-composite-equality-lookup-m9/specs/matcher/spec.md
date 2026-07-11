# Spec: Composite Equality Lookup M9.3.4

## ADDED Requirements

### Requirement: compiler extracts a leading equality lookup prefix

The compiler SHALL preserve an ordered lookup component for every safely
indexable direct-path Join equality in the maximal leading predicate prefix.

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

### Requirement: eligible composite equalities use one execution-local lookup

A cardinality `one` pattern with two or more compiled lookup components SHALL
narrow candidates through an ordered composite key built from supported scalar
keys.

#### Scenario: mixed component key kinds

- GIVEN a composite equality over string tenant and numeric user key
- AND candidate values are homogeneous at each component position
- WHEN the Join is matched
- THEN lookup selects only candidates matching both components
- AND every selected candidate evaluates the full predicate sequence

#### Scenario: identical first component and different second component

- GIVEN candidates sharing one tenant but having different user keys
- WHEN composite lookup is probed
- THEN candidates with a different user key are not selected

#### Scenario: components reference different previous bindings

- GIVEN one component joins the current fact to an account binding
- AND another component joins the current fact to a user binding
- WHEN composite lookup is probed for a partial binding
- THEN each previous value is resolved from its declared binding and path
- AND only candidates matching both components are selected

### Requirement: unsafe composite lookup preserves ordered fallback

Composite lookup SHALL use the original candidate sequence whenever any
component path, scalar key, or per-position key kind cannot preserve normal
expression semantics.

#### Scenario: heterogeneous second component

- GIVEN candidates whose tenant components are strings
- AND whose user-key components mix strings and numbers
- WHEN the composite equality Join is matched
- THEN matcher uses normal ordered expression evaluation
- AND existing strict equality errors are preserved

### Requirement: composite lookup preserves order and execution ownership

Composite lookup SHALL preserve partial-binding, candidate, Hit, and action
order, and its fact-dependent keys and buckets SHALL remain local to one
execution.

#### Scenario: interleaved composite candidates

- GIVEN previous bindings and candidate composite keys in interleaved input
  order
- WHEN the equality Join is matched
- THEN Hits remain ordered by previous binding expansion and candidate input
  order

#### Scenario: repeated composite lookup execution

- GIVEN one Engine executing two different composite-key fact sets
- WHEN the indexed Join is matched in each execution
- THEN each result contains only candidates from its own execution
