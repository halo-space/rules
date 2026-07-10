# Design: Compilation and Execution Resource Limits

## Public Configuration

`Limits` is one public value because compilation and execution form one engine
construction contract:

```rust
pub struct Limits {
    pub max_expression_bytes: usize,
    pub max_expression_tokens: usize,
    pub max_expression_depth: usize,
    pub max_expression_nodes: usize,
    pub max_bindings: usize,
    pub max_hits: usize,
}
```

`Limits::default()` provides finite production defaults. The existing API uses
that value. Callers needing a different boundary use
`Engine::from_json_with_limits`; cached and one-shot variants accept the same
value.

Limits are engine configuration, not business rules. They are not accepted in
Canonical JSON Rule IR and are not embedded into `Plan`.

## Compilation Accounting

Each expression embedded in a Pattern, assign Action, event payload, or invoke
arguments is checked independently.

- Source bytes are checked before lexing.
- Tokens are counted as they are emitted; EOF is not counted.
- Parser nesting counts recursive unary operands, grouped expressions, arrays,
  and function argument lists.
- Every AST leaf and operator is counted as one node.
- AST depth is computed while nodes are built, including left-associative
  binary chains that do not require recursive parsing.

All checks happen before the expression is accepted into the compiled model.
The parser checks nesting before descending recursively, preventing the unsafe
input from reaching process-stack exhaustion.

## Execution Accounting

`max_bindings` bounds the partial binding collection produced after every
Pattern for one rule. Expansion uses checked arithmetic before reserving exact
Cartesian capacity, and conditional matching checks the bound before every
successful push.

`max_hits` bounds the aggregate Hit collection across all rules before hit
policy runs. This is intentionally independent from `max_bindings`: many rules
can each produce a bounded binding set while their aggregate hits still grow
without a limit.

Exceeding either limit terminates execution with an error. The engine never
returns a partial `Output` and does not let hit policy hide an over-budget match.

## Plan Cache

Compilation limits participate in the Plan Cache key together with canonical
Rule JSON. Two construction requests with different compilation boundaries do
not share a cache entry. Execution limits do not affect Plan contents and are
stored on each Engine, so they do not participate in cache identity.

This prevents a Plan compiled under permissive limits from satisfying a later
strict construction request while still allowing engines with different
execution budgets to share a safely compiled Plan.

## Error Semantics

Every limit failure returns `ErrorCode::ResourceLimitExceeded`. The message
names the measured resource, configured maximum, and attempted value where it
is known. Rule compilation errors retain `rule_id`; runtime matching failures
are enriched with the active rule ID by the matcher boundary.

Allocation failure from `Vec::try_reserve` is reported through the same error
code. It is not represented as a semantic no-match.
