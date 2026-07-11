# Spec: Explicit Matcher States

## ADDED Requirements

### Requirement: quantified matching modes are explicit

The matcher SHALL represent `exists` and `not` execution modes with a dedicated
internal enum and SHALL exhaustively select their success conditions.

#### Scenario: exists finds a candidate

- GIVEN an `exists` pattern with at least one matching candidate
- WHEN quantified matching runs
- THEN the incoming binding is preserved

#### Scenario: not finds no candidate

- GIVEN a `not` pattern with no matching candidate
- WHEN quantified matching runs
- THEN the incoming binding is preserved

### Requirement: Join lookup has explicit empty and ready states

A successfully constructed Join lookup SHALL be either explicitly empty or
ready with both a non-optional key shape and its candidate buckets.

#### Scenario: no candidates exist

- GIVEN valid lookup descriptors and an empty candidate slice
- WHEN the lookup is built and probed
- THEN it returns an empty candidate slice
- AND it does not require a previous binding value to do so

#### Scenario: candidates establish a lookup shape

- GIVEN one or more candidates with compatible lookup keys
- WHEN the lookup is built
- THEN the first candidate establishes the non-optional key shape
- AND all buckets belong to the same ready state

### Requirement: matcher behavior remains unchanged

The type-state refactor SHALL NOT change matcher results, predicate evaluation
order, short-circuiting, strict errors, candidate-visit accounting, ordered
fallback, or execution ownership.

#### Scenario: unsafe lookup key

- GIVEN candidate keys that cannot safely form one lookup shape
- WHEN the matcher builds the lookup
- THEN it uses the original ordered candidate scan
- AND existing expression behavior is preserved
