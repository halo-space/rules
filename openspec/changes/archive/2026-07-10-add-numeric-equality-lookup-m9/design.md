# Design: Numeric Equality Lookup M9.3.3

## Numeric Equality Key

The expression layer owns a crate-internal hashable key for JSON numbers:

```rust
enum NumberKey {
    Integer(i128),
    Float(u64),
}
```

Key construction follows the evaluator's existing numeric equality classes:

- signed and unsigned JSON integers become `Integer(i128)`;
- finite integral floats in the JSON integer interval `[-2^63, 2^64)` become
  the same `Integer(i128)` value;
- all remaining finite floats become `Float(value.to_bits())`;
- `0`, `0.0`, and `-0.0` therefore share `Integer(0)`.

The upper bound is exclusive because `2^64` is the first float outside the
unsigned JSON integer range. This keeps `u64::MAX` distinct from
`18446744073709551616.0`, while allowing the integral float `2^63` to match the
unsigned integer `2^63`. Exact integer values beyond the f64 precision boundary
remain distinct from neighboring rounded floats.

The helper returns no key if a finite numeric representation cannot be
established. Callers treat that result as an optimization failure, not as a
semantic mismatch.

## Matcher Integration

The existing lookup key gains one variant:

```rust
enum Key {
    String(String),
    Bool(bool),
    Number(NumberKey),
}
```

All numeric representations belong to one `Number` key kind. A candidate set
containing only numbers may therefore mix integer and floating representations
when their canonical keys preserve evaluator equality. A candidate set mixing
numbers with strings or booleans remains heterogeneous and causes the whole
lookup to fall back to the original ordered scan.

Lookup remains eligible only for the existing M9.3 direct-path descriptor and
`one` cardinality. No compiler or compiled-model change is required.

## Semantic Guardrails

- Every lookup-selected candidate still evaluates the complete original
  predicate sequence.
- Bucket vectors preserve Memory candidate order, and partial bindings remain
  the outer expansion order.
- Failed candidate-key or previous-binding-key conversion uses ordered scanning.
- Strict cross-type equality errors are preserved by heterogeneous fallback.
- Candidate visits used to build and probe lookup buckets remain charged to the
  existing execution budget.
- Number keys and buckets exist only during one pattern match in one execution.

## Benchmark Comparison

The Beta benchmark adds `indexed_number` with numeric fixtures and an eligible
leading equality predicate. `fallback_number` uses the same fixtures and hit
count but puts a harmless Alpha predicate before the equality, making lookup
extraction deliberately ineligible under current ordered-predicate rules.

This compares numeric indexing with the current ordered fallback without
changing key types, fixture relationships, or business results.

## Deferred Work

- Composite and multi-column equality keys.
- Equality lookup after an earlier predicate.
- Range indexes.
- Shared Alpha/Beta nodes, incremental matching, Rete, and Phreak propagation.
