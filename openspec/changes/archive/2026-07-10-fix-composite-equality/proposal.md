# Change: Make Composite Equality Recursive

## Why

Numeric equality already treats JSON integer and floating representations as
one number type without losing large-integer precision. Arrays and objects,
however, delegate to `serde_json::Value` equality, so the numeric contract is
lost inside composite values: `1 == 1.0` is true while `[1] == [1.0]` is false.
Membership operations inherit the same inconsistency.

## What Changes

- Compare arrays element by element through the engine's equality semantics.
- Compare objects by key set and recursively compare corresponding values.
- Preserve strict errors for values of different JSON types at any depth.
- Reuse the same semantics for `==`, `!=`, `in`, `not in`, and
  `list.contains`.
- Document nested composite equality explicitly.

## Impact

- Affected code: expression evaluator equality.
- Affected docs: expression type and membership rules.
- No public API, Rule IR, AST, matcher, or action contract changes.
