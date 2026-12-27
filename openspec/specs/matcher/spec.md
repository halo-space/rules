# matcher Specification

## Purpose

Define stateless multi-Fact matching, mode, Memory indexing, ordered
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
- WHEN `Engine::build` is called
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

The type index SHALL NOT change pattern order, binding expansion, mode,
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

### Requirement: mode semantics are preserved

Alpha filtering SHALL preserve `one`, `exists`, and `not` semantics, including
candidate order and quantified-pattern short-circuit behavior.

#### Scenario: Alpha exists condition

- GIVEN multiple facts satisfying a current-binding-only condition
- WHEN the pattern mode is `exists`
- THEN each incoming partial binding produces at most one outgoing binding

#### Scenario: Alpha not condition

- GIVEN no fact satisfying a current-binding-only condition
- WHEN the pattern mode is `not`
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
mode `one` pattern starts with a safely indexable direct path equality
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

- GIVEN an eligible equality predicate with mode `exists` or `not`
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
equality. This includes retained integers beyond 64 and 128 bits and mixed
finite floating operands. Key construction SHALL respect the value budget
of the original operand before normalization.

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

#### Scenario: Adjacent wide keys

- **WHEN** an indexed equality join receives a retained integer and both that value and its adjacent integer as candidates
- **THEN** only the equal candidate shares its bucket and receives a comparison visit
- **AND** a forced scan and a composite lookup return the same ordered matches

#### Scenario: Unavailable or excessive numeric keys

- **WHEN** an operand cannot be normalized or exceeds its value budget
- **THEN** lookup falls back to ordered evaluation and preserves the first reachable error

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

### Requirement: eligible composite equalities use one execution-local lookup

A mode `one` pattern with two or more compiled lookup components SHALL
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
mode, short-circuiting, strict errors, hit policy input, and action
bindings.

#### Scenario: multi-Fact Join remains ordered

- GIVEN a user-order equality Join with interleaved input Facts
- WHEN the scan matcher uses Fact handles
- THEN matched bindings have the same order and FactRef values as before

### Requirement: Stateless replay preserves observable matches

Public Engine tests SHALL check ordered matched rule IDs and fact references for changing input snapshots across all four policies. The tests SHALL cover joins, quantified witnesses, empty negative matches, strict error order and recovery without invoking a second matcher.

#### Scenario: Orders change between executions

- **WHEN** a host adds, changes, withdraws and reinserts orders, payments or holds
- **THEN** each execution yields the expected bindings or error for that snapshot alone

#### Scenario: Multiple rules could fail

- **WHEN** a later rule could fail on an earlier fact
- **THEN** the first failing rule in source order supplies the error and path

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

### Requirement: Mixed predicates bound temporary results by candidate count
The matcher SHALL retain at most one Alpha progress record per reached candidate
within a mixed stage and none when there is only one prefix. It SHALL preserve
ordered predicate evaluation, first errors, visits and host calls.

#### Scenario: A later prefix advances further
- GIVEN an Alpha passes and a Join stops the first prefix
- WHEN another prefix passes that Join for the same candidate
- THEN the earlier Alpha is reused and a newly reached Alpha runs once

#### Scenario: A cached rejection follows a failing Join
- GIVEN a prefix reached an Alpha that rejected a candidate
- WHEN an earlier Join for the same candidate raises an error on the next prefix
- THEN that error is returned before the cached rejection can be used

#### Scenario: A single prefix scans unique candidates
- GIVEN one prefix and a scan or lookup bucket
- WHEN the stage checks mixed predicates
- THEN it allocates no Alpha cache entries and stops at the normal short circuit

### Requirement: Shared bindings preserve ordered expansion

The matcher SHALL preserve logical rows, candidate and prefix ordering, policy
selection, first errors, statistics and sorted identity fields when expanding
shared prefixes. A binding SHALL identify the same fact through action writes.

#### Scenario: Siblings from the same prefix

- **WHEN** a pattern extends a prefix with multiple matching facts
- **THEN** each row has an independent last binding and the same prior identities
- **AND** subsequent quantified patterns retain no witness binding
- **AND** matches and command bindings are ordered by name

#### Scenario: Completion before selection

- **WHEN** a later candidate raises an error or crosses a matching budget
- **THEN** that error is reported even when first policy already has a hit
- **AND** a successful run counts every logical visit, partial binding and hit

### Requirement: Join scopes follow candidate selection

The matcher SHALL select candidates before allocating an expression scope or
variable slots for a prefix. A confirmed index miss SHALL skip evaluation
without changing visits, binding order, counters or diagnostic locations.

#### Scenario: Empty bucket followed by matches

- **WHEN** a prefix maps to an empty bucket and a later prefix matches
- **THEN** the empty prefix consumes no evaluation scope, host calls or additional visits
- **AND** matching candidates are visited and checked in their original order

#### Scenario: A probe declines

- **WHEN** an index build or a previous key cannot safely exclude candidates
- **THEN** the matcher uses the original ordered scan at the same stage or prefix
- **AND** construction visits remain charged and the next visit limit precedes predicate evaluation
- **AND** the first reached expression error keeps its original location

#### Scenario: Quantified joins

- **WHEN** an exists or not condition depends on a previous binding
- **THEN** it retains scan order, visit counts and first-witness short circuiting
- **AND** an empty candidate list keeps only not prefixes without allocating a condition scope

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
