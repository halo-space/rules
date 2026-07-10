# matcher Specification

## Purpose

Define stateless multi-Fact matching, cardinality, Memory indexing, ordered
Alpha/Join predicates, and conservative Beta lookup behavior.

## Requirements
### Requirement: engine returns matched rules

The engine SHALL return matched rule IDs when facts satisfy rule patterns.

#### Scenario: one matching fact

- GIVEN a rule with pattern type `order`, binding `order`, and where
  `order.amount >= 10000`
- AND an input order fact with amount `10000`
- WHEN `Engine::execute` is called
- THEN output contains matched rule `high_risk_order`

#### Scenario: one non-matching fact

- GIVEN the same rule
- AND an input order fact with amount `50`
- WHEN `Engine::execute` is called
- THEN output has no matches

### Requirement: missing fact type does not match

The engine SHALL not match a pattern when no input fact has the required type.

#### Scenario: missing order fact

- GIVEN a rule with pattern type `order`
- AND only a `user` fact is provided
- WHEN `Engine::execute` is called
- THEN output has no matches

### Requirement: duplicate pattern bindings are rejected

The compiler SHALL reject duplicate pattern binding names within one rule.

#### Scenario: duplicate binding name

- GIVEN a rule with two patterns using the same `as` binding
- WHEN `Engine::from_json` is called
- THEN it returns an error with code `DuplicatePatternBinding`

### Requirement: execution memory owns fact lookup

Each execution SHALL build one execution-local Memory containing facts and a
fact-type index, and matcher candidate selection SHALL query that Memory.

#### Scenario: interleaved fact types

- GIVEN facts of multiple types in interleaved input order
- WHEN a pattern requests one fact type
- THEN Memory returns only facts of that type
- AND their relative input order is preserved

### Requirement: missing types have no candidates

Memory SHALL return an empty candidate set for a fact type absent from the
execution input.

#### Scenario: pattern type is absent

- GIVEN Memory containing only user facts
- WHEN matcher requests order candidates
- THEN no candidates are returned
- AND the rule does not match

### Requirement: execution memory is isolated

Memory and its index SHALL belong to one execution and SHALL NOT be stored in a
Plan Cache or shared by Engine executions.

#### Scenario: same Engine executes different facts

- GIVEN one Engine
- WHEN it executes twice with different fact sets
- THEN each match uses only the facts and type index from its own execution

### Requirement: existing matcher semantics are preserved

The type index SHALL NOT change pattern order, binding expansion, cardinality,
hit ordering, or action execution semantics.

#### Scenario: indexed multi-fact join

- GIVEN a rule joining user and order facts
- WHEN facts satisfy the existing join expression
- THEN the same ordered hits and bindings are produced as before indexing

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

### Requirement: conjunctions compile to ordered predicates

The compiler SHALL flatten top-level `&&` expressions into predicates in their
original left-to-right order and SHALL classify each predicate independently as
Alpha or Join.

#### Scenario: equality followed by current-fact filter

- GIVEN `order.userId == user.id && order.active == true`
- WHEN the condition is compiled for the order pattern
- THEN the first predicate is Join
- AND the second predicate is Alpha

#### Scenario: nested disjunction

- GIVEN `order.userId == user.id && (order.vip || order.manual)`
- WHEN the condition is compiled
- THEN the disjunction remains one Alpha predicate
- AND its internal expression is not split

### Requirement: extracted predicates preserve short-circuit behavior

The matcher SHALL evaluate ordered predicates left to right and SHALL compute a
mixed Alpha predicate only if evaluation reaches it.

#### Scenario: false Join precedes invalid Alpha

- GIVEN a candidate whose first Join predicate is false
- AND a later Alpha predicate would return an expression type error
- WHEN the candidate is matched
- THEN the candidate is rejected without evaluating the later Alpha predicate

### Requirement: eligible equality joins use an execution-local lookup

The matcher SHALL narrow candidates through an execution-local lookup when a
cardinality `one` pattern starts with a safely indexable direct path equality
between the current and one previous binding.

#### Scenario: homogeneous string identifiers

- GIVEN order candidates with string `userId` values
- AND user partial bindings with string `id` values
- WHEN `order.userId == user.id` is matched
- THEN lookup buckets return only corresponding order candidates
- AND candidate order within each user binding is preserved

#### Scenario: reversed operands

- GIVEN `user.id == order.userId` as the first predicate
- WHEN the condition is compiled
- THEN the same current-to-previous lookup descriptor is produced

### Requirement: selected candidates still evaluate the full condition

The lookup SHALL be only a candidate narrowing hint. Every selected candidate
SHALL evaluate all ordered predicates according to normal expression semantics.

#### Scenario: equality matches but residual predicate fails

- GIVEN an order with a matching user ID and an inactive status
- WHEN the condition also requires `order.active == true`
- THEN the order does not match

### Requirement: unsafe lookup falls back to ordered scanning

The matcher SHALL use the original candidate sequence when key compatibility or
path safety cannot be proven.

#### Scenario: heterogeneous equality types

- GIVEN candidate join values containing both strings and numbers
- WHEN a string previous-binding value is matched
- THEN matcher uses normal expression evaluation
- AND existing strict equality type errors are preserved

#### Scenario: quantified pattern

- GIVEN an eligible equality predicate with cardinality `exists` or `not`
- WHEN the pattern is matched
- THEN normal ordered quantified matching is used

### Requirement: optimization state remains execution-local

Fact-dependent lookup buckets and Alpha predicate results SHALL NOT be stored in
Plan, Engine, Memory, or Plan Cache.

#### Scenario: repeated Engine execution

- GIVEN one Engine executing different fact inputs
- WHEN an indexed Join is matched in each execution
- THEN each lookup contains only candidates from its own execution

### Requirement: matching order remains stable

Beta lookup optimization SHALL NOT change partial-binding order, candidate order,
hit ordering, or action ordering.

#### Scenario: multiple users and orders

- GIVEN users and corresponding orders in interleaved input order
- WHEN the equality Join is matched
- THEN hits remain ordered by user binding expansion and order input order
