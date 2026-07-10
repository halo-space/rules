# Design: Model Stage Names

## Naming Rule

```text
Pipeline stage: Raw -> Typed -> Compiled -> Plan
Domain entity:  Rule / Pattern / Action
```

Stage modules provide the namespace:

```rust
raw::Rule
typed::Rule
typed::Pattern
typed::Action
compiled::Rule
compiled::Pattern
compiled::Action
```

The root stage containers retain their concise names:

```rust
Raw
Typed
Compiled
Plan
```

## Visibility

Stage modules and entities are `pub(crate)`. `model.rs` re-exports only root
stage containers and stage-neutral types such as `Cardinality` and `HitPolicy`.
Compiled template types remain under the `compiled` namespace.

The previous prefixed names are removed directly. The crate is pre-release and
does not maintain internal compatibility aliases.

## Runtime Names

- `Bindings` names the map carried by a hit; it is not a ruleset stage.
- `apply_policy` names the runtime operation more clearly than `apply`.
- `Context` and `Memory` are implementation names. `Working Memory` and Agenda
  remain valid only when discussing established rules-engine concepts.

## Error Codes

`ErrorCode` variants use natural condition names and do not repeat `Error`:

```text
InvalidJson / InvalidSchema / InvalidFact
DuplicateRuleId / DuplicatePatternBinding / DuplicateFactId
UnknownPatternReference / UnknownExpressionReference / UnknownActionType
ExpressionParse / ExpressionEvaluation
InvalidCacheCapacity
```

The previous variants are removed without aliases. Decision Table diagnostic
strings are a separate future contract and are not rewritten as runtime
`ErrorCode` variants.
