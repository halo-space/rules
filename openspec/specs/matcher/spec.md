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
- THEN decision contains matched rule `high_risk_order`

#### Scenario: one non-matching fact

- GIVEN the same rule
- AND an input order fact with amount `50`
- WHEN `Engine::execute` is called
- THEN decision has no matches

### Requirement: missing fact type does not match

The engine SHALL not match a pattern when no input fact has the required type.

#### Scenario: missing order fact

- GIVEN a rule with pattern type `order`
- AND only a `user` fact is provided
- WHEN `Engine::execute` is called
- THEN decision has no matches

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

### Requirement: numeric lookup preserves expression equality semantics

An eligible equality Join over homogeneous numeric values SHALL use canonical
lookup keys whose equivalence is exactly compatible with expression numeric
equality.

#### Scenario: integer and integral float representations

- GIVEN previous and current direct paths containing equal numeric values
- AND one value is represented as a JSON integer and the other as an integral
  float
- WHEN the equality Join is matched
- THEN both values resolve to the same lookup bucket
- AND the selected candidate still evaluates the original equality predicate

#### Scenario: large integer precision boundary

- GIVEN integer `9007199254740993`
- AND floating value `9007199254740992.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to different keys
- AND the equality Join does not produce a false match

#### Scenario: unsigned integer upper boundary

- GIVEN integer `18446744073709551615`
- AND floating value `18446744073709551616.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to different keys
- AND the equality Join does not produce a false match

#### Scenario: unsigned value at signed boundary

- GIVEN unsigned integer `9223372036854775808`
- AND integral float `9223372036854775808.0`
- WHEN numeric lookup keys are built
- THEN the values resolve to the same key
- AND the equality Join matches them

### Requirement: numeric lookup failure preserves ordered fallback

Numeric lookup SHALL be an optional narrowing hint and SHALL fall back to the
original candidate sequence whenever key construction or homogeneous key-kind
validation cannot preserve expression behavior.

#### Scenario: mixed string and number candidates

- GIVEN candidate direct-path values containing both strings and numbers
- WHEN the equality Join is matched
- THEN matcher uses normal ordered expression evaluation
- AND existing strict cross-type equality errors are preserved

### Requirement: numeric lookup preserves order and execution ownership

Numeric lookup SHALL preserve partial-binding, candidate, Hit, and action order,
and its fact-dependent keys and buckets SHALL remain local to one execution.

#### Scenario: multiple numeric keys and candidates

- GIVEN multiple previous bindings and numeric candidate keys in interleaved
  input order
- WHEN the equality Join is matched
- THEN Hits remain ordered by previous binding expansion and candidate input
  order

#### Scenario: repeated numeric lookup execution

- GIVEN one Engine executing two different numeric fact sets
- WHEN an indexed numeric Join is matched in each execution
- THEN each result contains only candidates from its own execution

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

### Requirement: handle conversion preserves scan semantics

The handle-based scan matcher SHALL preserve candidate order, binding order,
cardinality, short-circuiting, strict errors, hit policy input, and action
bindings.

#### Scenario: multi-Fact Join remains ordered

- GIVEN a user-order equality Join with interleaved input Facts
- WHEN the scan matcher uses Fact handles
- THEN matched bindings have the same order and FactRef values as before

### Requirement: scan oracle produces canonical snapshots

The crate-internal scan oracle SHALL rebuild a stateless snapshot after each
valid fixture operation and SHALL represent matches by observable rule ids and
FactRef bindings rather than internal handles.

#### Scenario: operation sequence is replayed

- GIVEN a deterministic sequence of insert, update, and retract fixture changes
- WHEN the scan oracle replays the sequence
- THEN each snapshot contains only Facts present after that change
- AND snapshot ordering follows the current scan matcher

### Requirement: scan errors remain comparable

The scan oracle SHALL retain the complete Error metadata returned by matching,
including code, rule id, path, and message.

#### Scenario: strict error is reached

- GIVEN a fixture whose rule expression returns a strict evaluation error
- WHEN the oracle produces a snapshot
- THEN the error is returned rather than converted to no-match
- AND its metadata can be compared with a future incremental backend

### Requirement: inserted Facts route by type

State insertion SHALL evaluate only ordered Pattern entries registered for the
inserted Fact type and SHALL retain path, Pattern, and Fact insertion order.

#### Scenario: unrelated Fact is inserted

- GIVEN an incremental Index contains only order Pattern entries
- WHEN a user Fact is inserted
- THEN no order Pattern predicate is evaluated
- AND the current order snapshot is unchanged

### Requirement: supported snapshots match the scan oracle

Settled candidate snapshots SHALL equal ScanOracle snapshots for supported
Rules containing ordered one, exists, or not Patterns with Alpha or Join
predicates.

#### Scenario: quantified Facts are inserted

- GIVEN the same supported quantified Plan and ordered Fact inserts
- WHEN State and ScanOracle settle after each insert
- THEN their matches, bindings, ordering, and errors are equal

### Requirement: settling preserves canonical error precedence

Candidate snapshot settling SHALL report stored strict expression errors in rule
source order and Fact insertion order rather than discovery time.

#### Scenario: later rule error is discovered first

- GIVEN a later rule errors for an earlier inserted Fact
- AND an earlier rule errors for a later inserted Fact
- WHEN the candidate snapshot is settled
- THEN the earlier rule error is returned
- AND its metadata equals the scan oracle error

### Requirement: hit policy consumes canonical candidate Hits

Candidate snapshot settling SHALL create ordered Hits before applying the
existing all, first, priority, or unique hit policy.

#### Scenario: priority rules match

- GIVEN supported rules with different salience values match inserted Facts
- WHEN the candidate snapshot is settled with priority policy
- THEN it selects the same ordered matches as the scan oracle

### Requirement: Join propagation uses previous bindings

For a cardinality-one Pattern, a Join predicate SHALL evaluate with the current
candidate and all bindings from previous Patterns.

#### Scenario: order joins to user

- GIVEN a user Pattern precedes an order Pattern
- AND the order condition compares order.userId with user.id
- WHEN matching Facts are inserted
- THEN only corresponding user-order tuples become Hits

### Requirement: inserted Facts extend existing paths

For cardinality-one Pattern positions, inserting a Fact SHALL enumerate only
combinations containing its handle while allowing existing Facts in other
Pattern positions.

#### Scenario: later Pattern completes a tuple

- GIVEN a user Fact is already present
- AND no matching order Fact is present
- WHEN the order Fact is inserted
- THEN one new joined tuple and Hit are created

#### Scenario: earlier Pattern arrives after later Facts

- GIVEN order Facts are already present
- AND no user Fact is present
- WHEN a matching user Fact is inserted
- THEN the existing order candidates are joined
- AND the same Hits as a full scan are produced

### Requirement: prefix evaluations are deduplicated

The candidate SHALL create at most one evaluation for one Rule, Pattern
position, incoming cardinality-one handle prefix, and candidate FactHandle, and
at most one terminal Hit for one ordered bound-handle tuple.

#### Scenario: repeated Fact type Patterns

- GIVEN two cardinality-one Patterns use the same Fact type
- WHEN one inserted Fact can occupy either Pattern position
- THEN each logical ordered tuple appears once
- AND no duplicate Hit is emitted

### Requirement: Join errors preserve source semantics

Join propagation SHALL preserve previous-binding visibility, predicate order,
left-to-right short-circuiting, and canonical error precedence.

#### Scenario: false Join suppresses later error

- GIVEN an earlier Join predicate is false
- AND a later Alpha predicate would return a strict error
- WHEN the tuple is evaluated
- THEN the later predicate is not evaluated
- AND the scan and candidate errors remain equal

### Requirement: exists uses the first ordered witness

Each reachable exists frontier SHALL evaluate candidates in FactHandle order
until its first true result or strict error and SHALL emit at most one outgoing
prefix.

#### Scenario: later candidate follows a witness

- GIVEN an exists frontier already has a matching witness
- AND a later candidate would return a strict error
- WHEN the later candidate is inserted
- THEN it is not evaluated
- AND the existing outgoing prefix remains active

### Requirement: not deactivates its downstream prefix on the first witness

Each reachable not frontier SHALL emit one outgoing prefix only while all
evaluated candidates are false, and its first true witness SHALL make that
prefix and downstream Hits unreachable.

#### Scenario: witness arrives after a not Hit

- GIVEN a not frontier has no matching candidate and currently produces a Hit
- WHEN a matching candidate is inserted
- THEN the Hit is absent from the next snapshot
- AND later candidates remain unevaluated while the witness exists

### Requirement: quantified frontiers are prefix-local

A quantified Join condition SHALL maintain independent ordered frontier state
for each incoming cardinality-one bound prefix.

#### Scenario: orders exist for only one user

- GIVEN two user prefixes and an exists order Pattern joined by user id
- WHEN only one user has a matching order
- THEN only that user's prefix reaches the next Pattern

### Requirement: candidate arrival before a prefix is preserved

Creating an incoming prefix SHALL evaluate already stored candidates from the
beginning in FactHandle order.

#### Scenario: order arrives before user

- GIVEN candidate orders exist before a user prefix is created
- WHEN the user Fact is inserted
- THEN its quantified frontier evaluates the existing orders in order
- AND the snapshot equals a full scan

### Requirement: empty not frontiers are active

A reachable not frontier with no candidate Facts SHALL emit its incoming prefix.

#### Scenario: no Facts are inserted

- GIVEN a Rule contains one terminal not Pattern
- WHEN a fresh State is settled
- THEN the Rule produces one Hit with no quantified binding
