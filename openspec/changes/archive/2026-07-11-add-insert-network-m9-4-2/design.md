# Design: Insert-Only Alpha Network M9.4.2

## 1. Supported Envelope

The candidate network accepts a Plan only when every compiled Rule has:

- exactly one Pattern;
- cardinality one;
- no condition, or a condition containing only ordered Alpha predicates.

Any multi-pattern rule, exists/not cardinality, or Join predicate returns an
explicit Unsupported value during candidate compilation. Tests must never hide
unsupported behavior by calling the scan matcher.

The module remains compiled only under cfg(test). It is target implementation
code for later extension, but it is not a production execution path yet.

## 2. Immutable Topology

Network owns rule-local immutable topology:

    Fact type entry
      -> ordered Alpha path
      -> terminal metadata

Each Alpha path stores:

- source rule index, id, salience, and sequence;
- Fact type and binding name;
- cloned predicates in source order.

Fact type entries map to Alpha path identifiers in source rule order. Nodes are
not shared in this slice. Sharing remains an optimization after semantic parity.

The topology contains no Facts, handles, evaluation results, or Hits.

## 3. Execution State

State owns:

- one insert-only Memory;
- current external Fact identities for duplicate detection;
- one ordered evaluation list per Alpha path;
- caller-provided Limits.

Each evaluation record contains one FactHandle and Result<bool, Error>. The
result is computed when the Fact is inserted, but expression errors are stored
rather than immediately returned.

Storing errors is necessary because insertion is Fact-first while stateless
scan error precedence is rule-first.

## 4. Insert Propagation

State::insert performs:

1. max_facts and single-Fact validation;
2. duplicate external identity detection;
3. Memory insertion and stable handle allocation;
4. Fact type entry lookup;
5. ordered predicate evaluation for each eligible Alpha path;
6. append of the handle and evaluation result to that path state.

Predicate evaluation uses the same boolean condition helper as the scan matcher.
Predicates short-circuit left to right. An unrelated Fact type performs no node
evaluation.

Insert returns validation or Fact-count errors immediately. Strict expression
errors remain stored until snapshot settling.

## 5. Canonical Settling

State::snapshot traverses Alpha paths in source rule order. Within one path it
traverses evaluation records in Fact insertion order.

For each path:

1. account one candidate visit before observing the stored result;
2. return the first stored error reached in canonical order with the rule id;
3. collect matching handles while enforcing max_bindings;
4. enforce aggregate max_hits for the complete rule result;
5. create Hits with binding sequence equal to path match order.

After all paths settle, snapshot applies the existing hit policy and converts
Hits through the canonical MatchSnapshot representation.

This schedule preserves single-pattern scan error, binding, and Hit order even
when insert propagation discovered results in a different temporal order.

## 6. Memory Insertion

Memory gains an internal empty constructor and insert operation. Memory::new
uses the same insert operation for batch construction, so batch and candidate
network handles share one allocation rule.

Handles remain monotonically assigned and type candidate lists remain in Fact
insertion order. No update, retract, slot reuse, or revision is added here.

## 7. Differential Verification

Tests compile the same Plan for ScanOracle and Network:

- build an initial Fact sequence;
- insert Facts into State in input order;
- compare settled MatchSnapshot with a fresh scan snapshot;
- insert another Fact into both models;
- compare again.

A strict-error fixture must prove that a later rule error discovered during an
earlier insert does not outrank an earlier rule error reached later.

Unsupported fixtures must assert the exact compile rejection and must not run a
fallback matcher.

## 8. Resource Boundary

The test candidate reproduces configured max_facts, max_candidate_visits,
max_bindings, and max_hits results during insert or canonical settling.

Predicate work currently occurs before settling can report a candidate-visit
limit. This is acceptable only because the module is test-only. Production
integration remains prohibited until work accounting bounds actual propagation
at the time it occurs.

## 9. Deferred Work

- Engine::execute integration or production backend switching.
- Multiple Patterns and Beta Join state.
- exists/not ordered witness state.
- update and retract invalidation.
- shared Alpha nodes.
- persistent runtime API.
- Phreak lazy or segment scheduling.
