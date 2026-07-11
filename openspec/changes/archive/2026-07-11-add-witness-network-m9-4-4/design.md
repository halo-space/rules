# Design: Ordered Witness Network M9.4.4

## 1. Supported Envelope

Network compilation accepts one or more ordered Patterns using cardinality
`one`, `exists`, or `not`. Alpha and Join predicates remain supported in source
order. An empty rule path remains malformed and no unsupported shape invokes a
scan fallback.

The module remains compiled only under `cfg(test)`. `Engine::execute` continues
to use the scan matcher.

## 2. Bound Prefix Identity

Only cardinality-one Patterns append a FactHandle to an outgoing prefix.
Quantified candidates are temporary witnesses and are not exposed to later
Patterns or Hits.

Candidate evaluations use this identity:

    rule index
      + Pattern position
      + ordered incoming cardinality-one handle prefix
      + candidate FactHandle

This replaces the M9.4.3 assumption that every Pattern contributes one handle.
Repeated generation of the same candidate evaluation remains deduplicated.

## 3. Quantified Frontier Identity

Each reachable quantified Pattern owns one execution-local frontier keyed by:

    rule index
      + Pattern position
      + ordered incoming cardinality-one handle prefix

The frontier has one valid state:

- `Open { next_candidate }`: all candidates before the cursor evaluated false;
- `Witness { handle }`: the first matching candidate was found;
- `Failed { handle }`: the first reachable strict error was stored for that
  candidate.

The cursor is an index into the append-only Memory type candidate order. It is
valid only for this insert-only slice. Update/retract cursor rewind and stale
state removal require M9.4.5.

## 4. Ordered Frontier Advancement

When a reachable frontier is created, it scans existing candidates from the
beginning. When another candidate is inserted, an open frontier resumes at its
cursor. Advancement stops at the first true result or strict error.

A witness suppresses every later candidate. A failed frontier also suppresses
later work because canonical matching would return that error first. This is
why a support count or eager evaluation of every candidate is incorrect.

Frontier output is:

- `exists`: active only in `Witness` state;
- `not`: active only in `Open` state after all current candidates are checked;
- either quantifier: inactive in `Failed` state.

## 5. Insert Propagation

Cardinality-one propagation keeps M9.4.3 behavior: the inserted handle is fixed
at each eligible one-Pattern position, successful candidates append to the
bound prefix, and prefix/candidate state is deduplicated.

At a quantified position:

1. ensure the incoming prefix has a frontier;
2. advance only an open frontier in FactHandle insertion order;
3. recurse without appending the witness handle when output is active;
4. when the inserted Fact creates an `exists` witness, propagate the newly
   active prefix to later Patterns;
5. when the inserted Fact creates a `not` witness, stop propagation and make
   previously stored downstream evaluations unreachable from snapshot.

Physical deletion of unreachable downstream caches is not required in this
test-only insert slice. Snapshot derives Hits only from currently active
frontiers, so stale evaluations cannot become selectable. Reverse-dependency
cleanup is required before update/retract and persistent-state exposure.

## 6. Empty Candidate State

A leading `not` Pattern is active before any candidate Fact exists. State
initialization therefore seeds reachable empty quantified frontiers through
consecutive leading `not` Patterns. This permits a terminal `not` rule to match
an empty Fact set and permits later one-Pattern inserts to traverse that path.

A leading `exists` Pattern has no output with an empty candidate set and stops
initial propagation.

## 7. Predicate Scope and Alpha Reuse

For every candidate, Alpha predicates receive only the current Pattern Fact.
Join predicates receive the current candidate and all preceding
cardinality-one bindings. Bindings from earlier `exists` or `not` Patterns are
not visible because the compiler never exposes them.

Pure Alpha quantified conditions retain scan semantics: candidates are tested
once in insertion order, the first witness or error is shared across incoming
prefixes, and the selected quantifier either clones all prefixes or returns no
prefixes. Conditions with a Join predicate, and Patterns without a condition,
advance independently for each incoming prefix.

Predicate order and left-to-right short-circuiting remain unchanged. A witness
suppresses errors from later candidates, and a false earlier predicate
suppresses later predicate errors on the same candidate.

## 8. Canonical Settling

Snapshot reconstructs active prefixes in this order:

    rule source order
      -> Pattern source order
      -> incoming prefix order
      -> candidate FactHandle order
      -> predicate source order

For `one`, every true candidate appends its handle. For `exists`, one incoming
prefix survives only when the first matching witness exists. For `not`, one
incoming prefix survives only when candidate exhaustion finds no witness.

Stored strict errors are surfaced only when canonical settling reaches their
frontier. Completed bound prefixes become Hits, then existing hit policy runs.

## 9. Resource Semantics

`max_facts`, `max_candidate_visits`, `max_bindings`, and `max_hits` retain their
current boundaries. Candidate visits stop at the first witness or error.
Quantified output never multiplies an incoming prefix, but successful prefix
cloning or retention remains bounded by `max_bindings`.

Predicate work still occurs during insert before canonical snapshot accounting.
The Network remains prohibited from production integration until propagation
itself has bounded work and recoverable state transitions.

## 10. Differential Verification

Compare Network State with ScanOracle for:

- leading and middle `exists` and `not` Patterns;
- candidates inserted before and after their incoming prefix;
- `exists` activation and later-candidate suppression;
- `not` initial output and witness invalidation;
- Alpha-only and Join-dependent quantified predicates;
- a false candidate followed by a strict error;
- a witness followed by a candidate that would error;
- quantified Patterns between multiple cardinality-one bindings;
- candidate-visit, binding, Hit, and policy boundaries.

## 11. Deferred Work

- Update/retract frontier rewind and reverse-dependency invalidation.
- Physical removal of unreachable prefix and candidate caches.
- Aggregate live network-state limits and operation rollback.
- Beta equality lookup and shared Alpha/Beta nodes.
- Public persistent runtime API.
- Engine integration and production matcher replacement.
