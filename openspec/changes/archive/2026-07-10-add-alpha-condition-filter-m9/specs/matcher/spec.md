# Spec: Alpha Condition Filter M9.2

## ADDED Requirements

### Requirement: compiler classifies pattern conditions

The compiler SHALL classify a condition as Alpha when it references only the
current pattern binding or no binding, and SHALL classify it as Join when it
references any previously exposed binding.

#### Scenario: later current-binding-only condition

- GIVEN a rule with an earlier `user` pattern
- AND a later `order` condition that references only `order`
- WHEN the rule is compiled
- THEN the order condition is classified as Alpha

#### Scenario: mixed multi-fact condition

- GIVEN a later order condition that references both `order` and `user`
- WHEN the rule is compiled
- THEN the whole condition is classified as Join
- AND the condition is not split into separate predicates

### Requirement: Alpha conditions filter candidates once

For each pattern match, an Alpha condition SHALL be evaluated independently of
partial bindings and its result SHALL be reused for binding expansion.

#### Scenario: multiple earlier bindings

- GIVEN multiple partial bindings before an Alpha pattern
- AND multiple facts of the Alpha pattern's type
- WHEN the rule is matched
- THEN each candidate's Alpha result is independent of the earlier bindings
- AND matching candidates expand every partial binding in stable input order

### Requirement: Join conditions retain binding context

A Join condition SHALL be evaluated with both the current candidate and all
previously exposed bindings required by the expression.

#### Scenario: order joined to user

- GIVEN users and orders with different user IDs
- WHEN `order.userId == user.id` is evaluated
- THEN only corresponding user and order bindings match

### Requirement: cardinality semantics are preserved

Alpha filtering SHALL preserve `one`, `exists`, and `not` semantics, including
candidate order and quantified-pattern short-circuit behavior.

#### Scenario: Alpha exists condition

- GIVEN multiple facts satisfying a current-binding-only condition
- WHEN the pattern cardinality is `exists`
- THEN each incoming partial binding produces at most one outgoing binding

#### Scenario: Alpha not condition

- GIVEN no fact satisfying a current-binding-only condition
- WHEN the pattern cardinality is `not`
- THEN each incoming partial binding is preserved

### Requirement: fact-dependent results remain execution-local

Alpha evaluation results SHALL NOT be stored in Plan, Engine, or Plan Cache.

#### Scenario: same Engine executes different facts

- GIVEN one compiled Engine with Alpha conditions
- WHEN it executes with different fact inputs
- THEN each execution evaluates only its own facts

### Requirement: reference validation is unchanged

Condition classification SHALL NOT permit unknown or forward binding
references.

#### Scenario: forward reference

- GIVEN a condition that references a later pattern binding
- WHEN the rule is compiled
- THEN compilation fails with `UnknownPatternReference`
