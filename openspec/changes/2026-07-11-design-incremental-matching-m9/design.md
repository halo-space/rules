# Design: Incremental Matching M9.4

## 1. Architecture Assessment

The current runtime has the correct coarse boundaries:

```text
Engine(Arc<Plan>, Limits)
  -> Context(Memory)
  -> match_rules
  -> Vec<Hit>
  -> hit policy
  -> action executor
  -> Output
```

The following parts remain valid:

- `Plan` is immutable and can be shared through caller-owned Plan Cache.
- Facts and all Fact-derived indexes belong to one execution.
- Matching is separate from hit selection and action execution.
- Actions operate only after the selected Hit set is fixed.
- Rule IR and expression AST describe semantics independently of the matching
  algorithm.

M9.4 therefore adds an internal layer rather than replacing the public model:

```text
Plan
  - compiled rules, expressions, and actions
  - immutable matching topology

Execution state
  - Facts and stable Fact identities
  - type and lookup indexes
  - Alpha results and partial bindings
  - quantified witness and evaluation-frontier state
  - current valid Hits
  - Output collectors
```

The current `match_rules` implementation remains the correctness oracle while
the new backend is developed. It must not become a permanent production mode,
compatibility flag, or second public representation.

## 2. Ownership

### Plan-owned data

Plan may own immutable topology compiled from the existing rule and expression
structures:

- stable node identifiers and directed edges;
- Fact type entry points;
- ordered predicate and pattern metadata;
- static equality lookup descriptors;
- terminal-to-rule mappings.

This topology contains no Facts, Alpha results, lookup buckets, partial
bindings, quantified frontier state, Hits, or action state. It is safe to share
through `Arc<Plan>` and Plan Cache.

### Execution-owned data

Each execution or future persistent runtime owns:

- Fact storage and external identity lookup;
- stable internal handles and insertion ordinals;
- all node memories and reverse dependencies;
- current partial bindings and quantified witness/frontier state;
- current valid Hits and their ordering keys;
- resource counters and Output collectors.

No Fact-derived state may be shared by separate `Engine::execute` calls or
stored in Plan Cache.

## 3. Stable Fact Identity

The external Fact identity remains `(type, id)`. Incremental state additionally
assigns an internal stable handle with:

- a unique handle identity;
- a monotonically assigned insertion ordinal;
- a revision that changes when Fact data is updated.

Bindings and node memories refer to the stable handle, never a mutable vector
position. Output continues to expose `FactRef { type, id }` and never exposes
the internal handle.

Lifecycle rules:

- `insert` rejects an external identity already present in the runtime.
- `update` requires an existing identity and replaces only Fact data.
- Fact `type` and `id` are immutable during `update`; changing identity is
  expressed as `retract` followed by `insert`.
- `update` preserves the handle and insertion ordinal and advances revision.
- `retract` removes the external identity mapping and all dependent state.
- Reinserting a previously retracted identity receives a new handle and a new
  insertion ordinal.

Exact public operation signatures and error variant names require a separate
stateful API OpenSpec change.

## 4. Network Shape

The baseline network models the existing ordered matcher without requiring all
classic Rete sharing optimizations on day one:

```text
Fact type entry
  -> ordered predicate stages
  -> pattern/cardinality stage
  -> partial-binding stage
  -> next pattern
  -> terminal Hit
```

A later implementation may represent these stages as Alpha and Beta nodes,
but their behavior is constrained by the current compiler and expression
semantics.

### Predicate order

Predicates remain in source order. A current-Fact-only predicate that appears
after a Join predicate must not be eagerly evaluated if the earlier Join can
short-circuit it. This preserves the current behavior where a false earlier
predicate can suppress a later strict expression error.

Alpha sharing is therefore allowed only when the shared computation is valid
at the same semantic prefix. The network must not move every current-Fact-only
predicate to a global Alpha stage merely because it has no previous binding
reference.

### Join lookup

Existing ordered equality lookup descriptors remain candidate-narrowing hints.
An incremental Beta stage may maintain execution-owned scalar or composite
buckets, but selected candidates still evaluate all original predicates in
order. Unsafe path or key combinations preserve the ordered evaluation path.

### Sharing

The first implementation may build rule-local nodes. Nodes may be shared
between rules only when their complete semantic prefix is equivalent,
including predicate order, strict errors, cardinality, and binding context.
Sharing is an optimization and is not required for correctness.

### Evaluation schedule

Strict expression errors make evaluation order observable. The stateless
adapter must settle work in the same canonical order as the current matcher:

```text
rule source sequence
  -> pattern source sequence
  -> incoming partial-binding order
  -> candidate Fact insertion ordinal
  -> predicate source sequence
```

An incremental operation may skip unaffected paths, but affected work follows
this same order. A shared or cached node may retain a successful or false
result, but it must not surface an expression error until canonical evaluation
reaches that path. Network scheduling therefore cannot be arbitrary even when
the final logical Hit set would be the same.

## 5. Partial Bindings and Match Identity

A partial binding contains handles for cardinality `one` patterns in source
pattern order. `exists` and `not` do not expose a candidate binding under the
current semantics.

A terminal match has one logical identity:

```text
rule index + ordered bound Fact handles
```

Handle revisions participate in validity, but not in the stable ordering key.
The runtime must not materialize duplicate Hits for one logical terminal
match.

Reverse dependencies connect each derived partial binding and Hit to the Fact
handles and quantified frontier state that justify it. This permits update and
retract to remove exactly the affected derivations.

## 6. Cardinality Propagation

### `one`

Every matching candidate creates one outgoing partial binding. Candidate order
follows Fact insertion ordinal, and outgoing tuple order is the existing outer
partial-binding order followed by candidate order.

### `exists`

Each incoming partial binding owns an ordered candidate frontier. Candidates
are evaluated by insertion ordinal until the first matching candidate is found.
That candidate is the current witness and creates exactly one outgoing partial
binding. Later candidates remain unevaluated while the witness is valid, so a
later strict expression error remains short-circuited exactly as it is today.

If the witness is updated or retracted, evaluation resumes from the earliest
affected candidate in order until another witness, an observable error, or the
end of candidates is reached. The witness is not added to public bindings.

### `not`

`not` uses the same ordered candidate frontier with inverse output. It produces
one outgoing partial binding only after every candidate has been evaluated in
order without finding a witness. Finding the first matching witness retracts
the outgoing binding and suppresses evaluation of later candidates.

If that witness is updated or retracted, ordered evaluation resumes. The
outgoing binding is recreated only when the frontier reaches the end with no
matching candidate.

A simple support count is insufficient because computing all supports eagerly
would expose errors that the current first-match short-circuit suppresses.

## 7. Fact Lifecycle Propagation

### Insert

1. Validate identity and Fact shape.
2. Allocate a handle, revision, and insertion ordinal.
3. Add the Fact to the type index.
4. Propagate it through eligible ordered predicate and pattern stages.
5. Advance affected quantified frontiers only when canonical evaluation
   reaches the new candidate.
6. Create new partial bindings and terminal Hits.

### Update

1. Resolve the existing handle.
2. Invalidate all derivations that depend on the old revision.
3. Replace Fact data and advance revision without changing insertion ordinal.
4. Rewind every affected quantified frontier to the earliest invalidated
   candidate when necessary.
5. Propagate the new revision as the same logical Fact identity.
6. Recreate only derivations valid for the new data.

Old derivations are removed before new derivations become selectable, so a Hit
from an obsolete Fact revision can never execute.

### Retract

1. Resolve and remove the handle from Fact and type indexes.
2. Remove all direct Alpha/Beta entries for the handle.
3. Recursively remove dependent partial bindings and terminal Hits.
4. Resume affected `exists` and `not` frontiers when the removed Fact was at or
   before their current witness.

A failed operation must not expose a partial Output. Recovery semantics for a
future long-lived public runtime are deferred to its API proposal; the current
stateless adapter aborts and discards the whole execution on error.

## 8. Deterministic Ordering

Propagation timing is not an ordering contract. Every inserted Fact receives a
stable ordinal, and each terminal match derives an ordering key from the
ordinals of cardinality `one` bindings in source pattern order.

For stateless execution:

- input Facts are inserted in input order;
- rule ordering remains source rule sequence;
- candidate and binding order remains lexicographic by pattern and Fact input
  order;
- hit policy continues to sort by salience descending, rule sequence
  ascending, then binding order ascending.

`update` preserves a Fact ordinal. `retract` followed by `insert` creates a new
ordinal after existing Facts. This gives future stateful execution a stable,
documented order without depending on hash iteration or node scheduling.

Error precedence follows the canonical evaluation schedule from Section 4.
Optimizations may remove work, but they may not report an error from a later
rule, tuple, candidate, or predicate before an earlier reachable error.

## 9. Valid Hits and Hit Policy

The incremental runtime maintains a set of currently valid terminal Hits. A
Hit is selectable only when every referenced Fact handle still exists at the
recorded revision and every quantified witness/frontier condition still holds.

Update and retract invalidate affected Hits before hit policy observes the
current set. Existing `all`, `first`, `priority`, and `unique` behavior applies
to that settled valid set.

M9.4 does not define repeated fire/consume cycles, focus stacks, agenda groups,
activation groups, or no-loop. It also does not require a Rust type named
`Activation` or `Agenda`; those are useful Drools concepts, not public naming
decisions.

## 10. Stateless Adapter

`Engine::execute` remains the first supported API:

```text
convert input Facts
  -> enforce max_facts and validate the complete input batch
  -> create fresh execution state
  -> register all input Facts in input order
  -> settle propagation
  -> materialize current Hits
  -> apply existing hit policy
  -> freeze selected Hits
  -> execute actions
  -> build Output and discard execution state
```

Action `assign` continues to mutate Output Facts after matching. It does not
call incremental `update` and does not activate another rule in the same
`Engine::execute`. Actions selected earlier may still observe prior assignments
during execution, exactly as they do now.

No public stateful constructor or persistent runtime handle is added by this
change. That API requires a separate naming and lifecycle review after the
internal model proves correct.

## 11. Errors and Resource Limits

The incremental backend preserves strict expression evaluation and never turns
an error into no-match. Predicate order and short-circuit behavior remain the
source of error observability.

For stateless execution, existing limits retain their roles:

- `max_facts` bounds inserted Facts;
- `max_candidate_visits` bounds actual candidate or predicate inspections;
- `max_bindings` bounds materialized partial bindings at the existing semantic
  boundary;
- `max_hits` bounds terminal Hits before policy.

An optimization may perform fewer actual inspections and therefore succeed
within a budget where the scan matcher exceeded it. It may not skip accounting,
silently truncate, or exceed configured live-state limits.

Before a persistent public runtime is exposed, Limits must also bound aggregate
live network state, including node entries, partial bindings, quantified
frontier records, and pending Hits. Exact field names and per-operation recovery
behavior are left to the implementation OpenSpec change.

## 12. Migration Plan

M9.4 should be implemented as reviewed slices:

1. Add stable internal Fact handles, insertion ordinals, and a differential
   test harness without changing production behavior.
2. Compile immutable rule-local topology and implement test-only insert-only
   propagation; keep `Engine::execute` on the scan matcher.
3. Add test-only cardinality `one` and ordered Join propagation with parity
   tests.
4. Add ordered `exists` and `not` witness/frontier propagation.
5. Add internal update and retract propagation plus randomized lifecycle tests.
6. Add live-state limits and benchmark cold stateless and localized mutation
   workloads.
7. Switch the production matcher only after parity and performance review,
   then remove the old scan implementation rather than retaining a permanent
   compatibility backend.

Each architecture or behavior slice requires its own accepted OpenSpec scope
before code changes.

## 13. Rete and Phreak Scope

The baseline is a deterministic incremental Alpha/Beta-style network. It may
reuse the following mature ideas:

- immutable topology with execution-owned node memories;
- left and right memories for partial bindings and Facts;
- reverse dependency removal;
- ordered witness/frontier state for quantified conditions;
- terminal match invalidation.

Phreak ideas such as lazy propagation, dirty segments, segment linking, and
rule-oriented evaluation are considered only after profiling the baseline.
They must not alter Rule IR semantics, predicate order, deterministic output,
or the stateless public API.

## 14. Deferred Work

- Public persistent runtime API and its final Rust names.
- Automatic rematching caused by action `assign`.
- Repeated fire-until-stable execution.
- `noLoop`, activation groups, agenda groups, focus, timers, and calendars.
- Truth Maintenance System and logical insertions.
- Cross-rule node sharing beyond proven equivalent prefixes.
- Phreak lazy and segment-level scheduling.
- Flow runtime and node orchestration.
