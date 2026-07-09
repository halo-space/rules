# Design: Action Registry M6

## Public API

The public API stays chainable:

```rust
let output = Engine::from_json(rule_json)?
    .action("risk.notify", |args| Ok(json!({ "ok": true, "args": args })))
    .execute(facts)?;
```

`Engine::action` takes ownership of `self` and returns `Self`, so regular
construction remains concise and handler registration can be composed before
execution.

## Handler Shape

Handlers receive rendered JSON args and return JSON output:

```rust
Fn(&serde_json::Value) -> Result<serde_json::Value, Error>
```

This keeps the first registry small:

- no async runtime requirement;
- no generic host context yet;
- no direct mutable access to facts;
- no hidden side-effect API beyond the registered closure.

## Runtime Behavior

For each selected hit:

1. Executor renders `invoke.args` using the same template rendering as `event`.
2. Executor looks up `invoke.name` in `Actions`.
3. Missing handler returns `InvokeActionNotRegistered`.
4. Registered handler is called synchronously.
5. Returned value is appended to `Output.invocations`.

## Future Work

- Async action handlers.
- Handler context with trace/span metadata.
- Timeout and retry policy.
- Action error policy.
- Separate function registry for expression calls.
