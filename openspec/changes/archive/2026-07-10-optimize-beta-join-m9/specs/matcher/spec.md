# Spec: Beta Join Optimization M9.3

## ADDED Requirements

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
