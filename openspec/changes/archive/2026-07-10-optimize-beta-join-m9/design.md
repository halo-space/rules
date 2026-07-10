# Design: Beta Join Optimization M9.3

## Ordered Predicates

The compiler flattens only top-level logical conjunctions:

```text
A && (B && C) -> [A, B, C]
```

The resulting predicate order is exactly left to right. Expressions under
`||`, `!`, function calls, comparisons, and other operators remain intact.

Each predicate is classified independently:

```rust
struct Condition {
    predicates: Vec<Predicate>,
    lookup: Option<Lookup>,
}

enum Predicate {
    Alpha(Expr),
    Join(Expr),
}
```

A predicate is Alpha when it references only the current pattern binding or no
binding. It is Join when it references a previously exposed binding.

## Short-Circuit Preservation

Predicates are evaluated in source order and stop at the first false predicate
or expression error. In mixed conditions, Alpha results are cached lazily for a
candidate only when evaluation reaches that predicate. This prevents extraction
from evaluating an Alpha predicate that the original `&&` expression would have
skipped.

Alpha-only conditions retain the M9.2 fast paths for `one`, `exists`, and `not`.

## Lookup Extraction

A Join lookup is eligible only when all conditions hold:

- Cardinality is `one` at runtime.
- The first Join predicate is also the first ordered predicate.
- The predicate is direct `==` between two paths.
- Exactly one path is rooted at the current binding.
- The other path is rooted at one previously exposed binding.

Reversed equality operands are normalized into current and previous paths.
Later predicates remain residual checks and are always evaluated for selected
candidates.

Requiring the equality to be first preserves short-circuit behavior: candidates
excluded by the lookup are candidates for which the original first predicate
would have returned false before evaluating any later predicate.

## Execution-Local Index

For one pattern match, runtime may build:

```text
join key -> candidate fact indices in Memory order
```

The first implementation indexes only homogeneous string or boolean values.
It falls back to the original candidate slice when:

- a candidate path is missing, nested through a non-object, or unsupported;
- candidate values have different JSON types;
- the previous binding value has a different or unsupported type;
- the pattern cardinality is `exists` or `not`;
- no eligible lookup was compiled.

This conservative boundary preserves strict equality errors. For example, a
string-to-number equality must still be evaluated by the normal matcher and
return the existing expression error instead of silently becoming a miss.

An empty candidate set returns no candidates without probing a previous path,
matching existing behavior.

## Ordering and Validation

- Index buckets preserve Memory candidate order.
- Partial bindings remain the outer expansion order.
- The complete ordered predicate sequence is evaluated on every candidate
  returned by the lookup.
- Unknown and forward references remain compilation errors.
- The lookup is an optimization hint in Plan, not a semantic replacement for
  the condition.

## Ownership

The compiled `Lookup` descriptor is stored in Plan. The fact-dependent lookup
table and Alpha result cache exist only while one pattern is matched in one
execution. Neither is stored in Memory, Engine, or Plan Cache.

## Deferred Work

- Numeric, null, array, and object lookup keys.
- Equality lookup after earlier Alpha or Join predicates.
- Composite and multi-column joins.
- Range indexes.
- Shared Beta nodes, incremental matching, Rete, and Phreak propagation.
