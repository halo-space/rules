# Spec: Incremental Matching Semantics M9.4

## ADDED Requirements

### Requirement: initial propagation matches stateless semantics

Fresh incremental propagation SHALL produce the same logical Hits as stateless
matching. This applies when one complete `Engine::execute` Fact input is
inserted in source order and both executions complete within configured limits.

#### Scenario: multi-Fact rule is initially loaded

- GIVEN users, orders, and products that satisfy a multi-pattern rule
- WHEN the Facts are inserted into fresh incremental state in input order
- THEN the same rule and binding combinations match
- AND no additional or missing Hit is produced

### Requirement: Fact insert propagates new derivations

Inserting a Fact SHALL evaluate only network paths eligible for its Fact type
and SHALL create every newly valid partial binding, quantified frontier state,
and terminal Hit.

#### Scenario: inserted order completes a Join

- GIVEN an existing user partial binding
- AND no matching order Fact
- WHEN a corresponding order is inserted
- THEN the user-order partial binding is created
- AND each newly complete rule produces one Hit

### Requirement: Fact update replaces old derivations

Updating Fact data SHALL invalidate every derivation that depends on the old
Fact revision before propagating the new revision.

#### Scenario: update breaks a Join

- GIVEN an order currently joined to a user and producing a Hit
- WHEN the order user identifier is updated to a non-matching value
- THEN the old partial binding and Hit are removed
- AND the obsolete Hit cannot be selected or executed

#### Scenario: update creates a Join

- GIVEN an order that does not join to any user
- WHEN its user identifier is updated to a matching value
- THEN only the new valid partial binding and Hit are created

### Requirement: Fact retract removes dependent derivations

Retracting a Fact SHALL remove all Alpha results, Join entries, partial
bindings, quantified frontier state, and Hits derived from that Fact while
preserving unrelated state.

#### Scenario: one joined Fact is retracted

- GIVEN two independent user-order matches
- WHEN one order is retracted
- THEN only the Hit depending on that order is removed
- AND the unrelated Hit remains valid

### Requirement: exists uses an ordered witness

Cardinality `exists` SHALL evaluate candidates in insertion order until the
first matching witness and SHALL produce exactly one outgoing binding while
that witness remains valid.

#### Scenario: multiple exists candidates

- GIVEN one incoming binding and two matching candidate Facts
- WHEN both candidates are present
- THEN exactly one outgoing binding exists
- AND the first candidate is the current witness
- AND the second candidate does not create a duplicate binding

#### Scenario: later exists candidate would error

- GIVEN an earlier candidate satisfies an `exists` pattern
- AND a later candidate would return a strict expression error
- WHEN the quantified pattern is settled
- THEN the later candidate is not evaluated
- AND retracting the witness resumes ordered evaluation at the next candidate

### Requirement: not uses an inverse ordered witness

Cardinality `not` SHALL evaluate candidates in insertion order and SHALL produce
exactly one outgoing binding only when the ordered frontier reaches the end
without a matching witness.

#### Scenario: first forbidden Fact is inserted

- GIVEN a `not` pattern currently has zero matching candidates
- AND its incoming binding produces an outgoing binding
- WHEN the first matching candidate is inserted
- THEN the outgoing binding and dependent Hits are removed
- AND later candidates remain unevaluated while that witness is valid
- AND retracting the witness resumes ordered evaluation

### Requirement: predicate order and strict errors are preserved

The network SHALL preserve source predicate order, left-to-right short-circuit
behavior, and strict expression errors. It SHALL NOT eagerly evaluate a later
Alpha predicate when an earlier Join predicate would have stopped evaluation.

#### Scenario: false Join precedes invalid Alpha

- GIVEN a candidate whose first Join predicate is false
- AND a later current-Fact predicate would return a type error
- WHEN the candidate is incrementally propagated
- THEN the later predicate is not evaluated
- AND the candidate is rejected without an error

### Requirement: settling preserves canonical error precedence

Incremental settling SHALL order affected evaluations by rule, pattern,
partial binding, candidate, and predicate source order before reporting a
strict expression error.

#### Scenario: two rules can return errors

- GIVEN two rules can reach strict expression errors for the same Fact set
- WHEN fresh incremental state is settled
- THEN the error reachable first under current rule and candidate order is
  returned
- AND node scheduling does not expose the later error first

### Requirement: terminal Hits are unique and revision-valid

The incremental runtime SHALL maintain at most one terminal Hit for one rule
and ordered bound-Fact identity combination, and a selectable Hit SHALL refer
only to current Fact revisions and valid quantified witness/frontier state.

#### Scenario: a later exists candidate is inserted

- GIVEN one Hit is justified by an `exists` pattern
- WHEN another candidate is registered after the current witness
- THEN no duplicate Hit is created
- AND the later candidate need not be eagerly evaluated

#### Scenario: supporting Fact is updated

- GIVEN a Hit records a dependency on one Fact revision
- WHEN that Fact is updated
- THEN the old Hit becomes invalid before the new revision is propagated

### Requirement: incremental match order is deterministic

Match ordering SHALL be derived from rule source order and stable Fact insertion
ordinals in pattern order, not hash iteration, node scheduling, or propagation
timing.

#### Scenario: initial input has interleaved Fact types

- GIVEN interleaved users and orders produce multiple bindings
- WHEN fresh incremental state is loaded in input order
- THEN Hit binding order matches the current nested pattern expansion order

#### Scenario: Fact data is updated

- GIVEN a Fact already has an insertion ordinal
- WHEN its data is updated and it matches again
- THEN its ordering position is preserved

### Requirement: incremental implementation has a differential oracle

Before replacing the production matcher, the implementation SHALL compare the
incremental backend with the current scan matcher across deterministic fixtures
and generated operation sequences.

#### Scenario: generated lifecycle sequence

- GIVEN a generated sequence of insert, update, and retract operations
- WHEN incremental state is settled and the scan oracle fully recomputes the
  current Fact snapshot after each operation
- THEN their current logical Hit sets and deterministic order are identical
- AND any difference fails the test rather than selecting a fallback backend
