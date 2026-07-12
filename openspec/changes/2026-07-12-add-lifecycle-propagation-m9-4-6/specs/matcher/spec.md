# Spec: Internal Lifecycle Propagation M9.4.6

## ADDED Requirements

### Requirement: update preserves identity and replaces derivations

The internal Network `update` operation SHALL preserve the FactHandle and
insertion ordinal, increment the revision, invalidate old derivations, and
propagate the new data before snapshot exposes Hits.

#### Scenario: update breaks a Join

- GIVEN a joined order and user currently produce a Hit
- WHEN the order user identifier is updated to a non-matching value
- THEN the old prefix and Hit disappear
- AND no stale Hit reaches policy or actions

#### Scenario: update creates a Join

- GIVEN an order has no matching user
- WHEN its user identifier is updated to a matching value
- THEN the new Join and Hit appear with the original insertion order

### Requirement: retract removes only dependent state

The internal Network `retract` operation SHALL remove the identity mapping,
invalidate all derivations depending on that handle, and preserve unrelated
prefixes, frontiers, and Hits.

#### Scenario: retract one of two independent matches

- GIVEN two independent user-order Hits exist
- WHEN one order is retracted
- THEN only its dependent Hit is removed
- AND the unrelated Hit remains in canonical order

### Requirement: quantified witnesses rewind

Updating or retracting an `exists` or `not` witness SHALL rewind the affected
frontier in insertion order and settle downstream state before returning the
current snapshot.

#### Scenario: retract an exists witness

- GIVEN an `exists` frontier is active on its first matching candidate
- AND a later candidate also matches
- WHEN the first witness is retracted
- THEN the later candidate becomes the witness
- AND exactly one downstream prefix remains

#### Scenario: retract a not witness

- GIVEN a `not` frontier is inactive because a witness exists
- WHEN that witness is retracted
- THEN the frontier resumes and the downstream prefix becomes active if no
  other witness matches

### Requirement: lifecycle errors and ordering remain deterministic

Lifecycle propagation SHALL preserve strict error precedence, stable Fact
ordering, and existing resource-limit boundaries after every operation.

#### Scenario: generated lifecycle sequence

- GIVEN a deterministic sequence of insert, update, and retract operations
- WHEN both Network state and ScanOracle apply each operation
- THEN their current logical Hits, order, and errors are identical
