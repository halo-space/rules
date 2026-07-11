# Design: Composite Equality Lookup M9.3.4

## Compiled Descriptor

An internal Condition stores zero or more ordered lookup components:

```rust
struct Condition {
    predicates: Vec<Predicate>,
    lookups: Vec<Lookup>,
}
```

Each Lookup continues to describe one normalized current-to-previous path
equality. No composite expression or runtime key is stored in Plan.

The compiler walks predicates from the start and collects the maximal prefix
for which every predicate is a safely normalized direct-path Join equality. It
stops at the first Alpha predicate, non-equality Join, unsafe path, or equality
that cannot be normalized to the current and one previous binding. Later
predicates are never inspected for lookup extraction.

This prefix rule preserves source-order short-circuiting: every candidate
excluded by the lookup would have returned false in one of the original leading
equalities before any later predicate could run.

## Runtime Key

Runtime uses existing scalar keys for one component and an ordered vector for
multiple components:

```rust
enum JoinKey {
    Scalar(Key),
    Composite(Vec<Key>),
}
```

The single-component path retains the existing scalar-key allocation behavior.
Composite component order follows source predicate order, so `(tenant, user)`
is distinct from `(user, tenant)`.

Each component position records one `KeyKind`. Positions may differ from one
another, allowing keys such as `(String, Number)`. All candidates must have the
same kind at each corresponding position. A missing path, unsupported scalar,
or per-position kind mismatch aborts lookup construction and restores the full
candidate sequence.

Previous-binding values are resolved with their component's own binding and
path. A missing binding, unsafe path, unsupported key, or kind mismatch during
probe also falls back for that partial binding.

## Semantic Guardrails

- Lookup remains limited to cardinality `one`.
- Every selected candidate evaluates all original predicates from the start.
- Candidate buckets preserve Memory input order.
- Partial bindings remain the outer expansion order.
- Candidate-key construction and selected-candidate evaluation use the existing
  execution candidate-visit budget.
- Fact-dependent keys and buckets remain local to one pattern match in one
  execution.
- Mixed scalar types inside one component position preserve strict expression
  errors through ordered fallback.

## Benchmark Comparison

Add `indexed_composite` and `indexed_single_component` using identical
multi-tenant facts, predicates, and business results. Both rules begin with
tenant equality; the composite rule puts user equality next, while the
single-component rule puts the harmless active Alpha predicate before user
equality, ending the extractable prefix at one component.

This isolates the benefit of narrowing large first-key buckets without relying
on unsupported types or changing fixture cardinality.

## Deferred Work

- Lookup extraction after an earlier Alpha or non-indexable Join predicate.
- Range and ordered composite indexes.
- Shared Alpha/Beta nodes, incremental matching, Rete, and Phreak propagation.
