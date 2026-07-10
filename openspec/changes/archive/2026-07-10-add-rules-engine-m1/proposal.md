# Change: Add Rules Engine M1

## Why

The project needs a real Rust crate skeleton with the public API already shaped
around the intended user experience:

```rust
let output = Engine::from_json(rule_json)?.execute(facts)?;
```

This allows the API, module boundaries, and internal pipeline to be validated
before adding expression parsing, matcher logic, actions, DSL, or Decision Table
support.

## What Changes

- Add Rust library crate baseline using Rust 1.97.0 and edition 2024.
- Add public `Engine` API.
- Add public `Fact`, `Output`, and `Error` types.
- Add `evaluate` convenience function.
- Add internal `Raw -> Typed -> Compiled -> Plan` pipeline.
- Add minimal JSON Rule IR deserialization and validation.
- Add minimal execute path returning an `Output`.
- Add tests covering the public API shape and basic validation.

## Impact

- Creates the foundation for later matcher, expression, action, cache, and
  observability work.
- Keeps internal stages hidden from normal callers.
- Does not implement real condition evaluation or action execution yet.
