# Design: Ordered Join Network M9.4.3

## 1. Supported Envelope

Network compilation accepts a Rule with one or more Patterns when every Pattern
has cardinality one. Conditions may contain Alpha and Join predicates. A Join
predicate is evaluated with the current candidate and all previous bindings.

Cardinality exists and not remain explicitly unsupported. No automatic fallback
to the scan matcher is allowed.

## 2. Immutable Rule Paths

Replace the single Alpha path with an immutable rule-local path:

    rule
      -> pattern 0
      -> pattern 1
      -> ...
      -> terminal

Each Pattern node stores its Fact type, binding name, and compiled predicates in
source order. Rule metadata remains attached to the terminal. The network
stores entry references by Fact type and Pattern position in rule source order.

No node sharing or equality lookup is added. Candidate enumeration uses the
Memory type index and its insertion order.

## 3. Prefix Evaluation State

State keeps a map from this identity:

    rule index + pattern position + ordered FactHandle prefix

to Result<bool, Error>. A prefix contains one handle for every Pattern through
the current position.

The map serves three purposes:

- successful prefixes can be extended by later inserted Facts;
- false prefixes do not create downstream work;
- strict errors remain available for canonical settling without being reported
  in Fact arrival order.

Terminal prefixes are the current logical matches. Repeated generation of one
prefix through different designated insertion positions is deduplicated by the
same key.

## 4. Insert Propagation

For each inserted Fact and each eligible Pattern position, propagation
enumerates combinations with that position fixed to the new handle and all
other positions selected from current ordered type candidates.

The recursive path:

1. evaluates the current Pattern only after all previous handles are bound;
2. builds Alpha scope from the current handle and Join scope from all bindings;
3. evaluates predicates left to right and stops on false or error;
4. stores the prefix Result;
5. continues only on true;
6. records a terminal true prefix as one logical match.

The new handle may also be selected in another Pattern position. A full tuple is
deduplicated by its ordered handle vector, so repeated-type Patterns do not
create duplicate Hits.

Propagation does not rebuild all combinations after each insert. Existing
prefix results are reused; only combinations containing the new handle are
enumerated.

## 5. Canonical Settling

Snapshot settling traverses:

    rule source order
      -> Pattern position
      -> ordered prefix handle tuple

At each prefix it accounts candidate work, returns the first reachable stored
error with the rule id, and enforces max_bindings at the successful-prefix
boundary. After the final Pattern, complete tuples become Hits and aggregate
max_hits is checked before the next rule.

The final tuple order is lexicographic by FactHandle ordinal in Pattern order,
which matches nested scan expansion. Existing hit policy then selects from the
settled Hits.

When a Pattern contains only Alpha predicates, the scan matcher evaluates each
current candidate once and then expands the successful candidates across all
incoming prefixes. The candidate keeps that boundary: `alpha_results` reuses
the current-Fact result, snapshot accounts one visit per current candidate,
and only then materializes the prefix product. A Pattern with no condition or
with any Join predicate accounts the incoming-prefix by candidate expansion.
This distinction keeps the candidate's limit and error behavior aligned with
the existing matcher without introducing a Beta lookup in this slice.

## 6. Join Scope and Errors

For an Alpha predicate, scope contains only the current Pattern binding. For a
Join predicate, scope contains the current binding and every previous binding.
No later binding is visible.

The shared condition evaluator preserves strict boolean errors and predicate
short-circuiting. A false earlier Join suppresses later Alpha or Join errors.

## 7. Differential Verification

Add fixtures covering:

- user then order equality Join;
- mixed Join followed by current-Fact Alpha predicate;
- multiple previous bindings and multiple candidate Facts;
- a repeated Fact type in two one-cardinality Patterns;
- a later insert that completes an existing partial combination;
- a Fact inserted for an earlier Pattern after later-type Facts already exist;
- canonical error precedence across Pattern positions and rules.

For every fixture, compare Network State snapshots with ScanOracle after the
initial inserts and after each later insert.

## 8. Resource Boundary

The candidate keeps M9.4.2's canonical max_facts, max_candidate_visits,
max_bindings, and max_hits checks. Prefix evaluation work may occur before
settling, so actual propagation-time budget enforcement remains a prerequisite
for production integration.

## 9. Deferred Work

- Beta equality lookup and composite lookup in the network.
- Shared Alpha/Beta nodes.
- exists/not ordered witness state.
- update/retract and stale-prefix invalidation.
- public stateful runtime API.
- Engine integration and production matcher replacement.
