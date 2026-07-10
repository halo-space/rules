# Design: Rules Engine M1

## Public API

M1 exposes the API shape first:

```rust
let engine = Engine::from_json(rule_json)?;
let output = engine.execute(facts)?;
```

Convenience API:

```rust
let output = rules::evaluate(rule_json, facts)?;
```

## Internal Pipeline

`Engine::from_json` owns the full compile path:

```text
JSON Rule IR
  -> Raw
  -> Typed
  -> Compiled
  -> Plan
  -> Engine
```

The internal stages are allowed to evolve without changing business-facing API.

## Type Visibility

- Public: `Engine`, `Fact`, `Output`, `Error`, `ErrorCode`, `Evaluate`.
- Internal: `Raw`, `Typed`, `Compiled`, `Plan`.

## M1 Execution Semantics

M1 execution is intentionally minimal:

- Creates an output for the rule set.
- Returns input facts unchanged as `facts`.
- Does not evaluate expressions.
- Does not execute actions.
- Leaves `matched`, `events`, `updated_facts`, and `invocations` empty.

This gives the project a small shell for later runtime behavior without
declaring compatibility before the first release.

## Validation

M1 validates:

- JSON is syntactically valid.
- Required top-level fields deserialize.
- Rule IDs are unique.
- Default values are normalized for mode and hit policy.

Future changes will add expression, pattern, action, and fact validation.
