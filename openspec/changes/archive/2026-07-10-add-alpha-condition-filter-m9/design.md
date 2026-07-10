# Design: Alpha Condition Filter M9.2

## Compile-Time Classification

Each compiled pattern stores an optional strong condition:

```rust
enum Condition {
    Alpha(Expr),
    Join(Expr),
}
```

Classification uses the expression's root binding references:

- A condition that references only the current pattern binding, or no binding,
  is Alpha.
- A condition that references any previously exposed binding is Join.
- Unknown and forward references remain compile errors.
- A mixed expression is classified wholly as Join. M9.2 does not split an `&&`
  expression into independent Alpha and Join predicates.

Only `one` patterns expose their binding to later patterns, matching the current
cardinality contract.

## Runtime Evaluation

For an Alpha condition, its result depends only on one candidate fact. The
matcher therefore evaluates candidates in Memory order without rebuilding the
same scope for every existing partial binding.

- `one` filters the type candidates once, then expands each partial binding with
  the filtered candidates in their original order.
- `exists` and `not` determine whether an Alpha candidate exists once, retaining
  candidate-order short-circuit behavior, then keep or reject all current
  partial bindings.
- Join conditions continue to run for each partial-binding and candidate pair.
- A pattern without a condition continues to use its type candidates directly.

This preserves hit and binding order. It also preserves the existing
short-circuit boundary for quantified patterns, so an unevaluated later
candidate cannot introduce a new expression error.

## Ownership

Alpha evaluation results are local to `match_patterns` processing for one rule
and one execution. They are not stored in Memory, Plan, Engine, or Cache because
they depend on execution facts.

## Deferred Work

- Extract Alpha conjuncts from mixed Join expressions.
- Share equivalent Alpha predicates between patterns or rules.
- Add Beta equality/range indexes.
- Add incremental Alpha/Beta or Rete-like networks.
- Evaluate Phreak-style lazy propagation and segment linking.
