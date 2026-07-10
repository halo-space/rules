# Design: Invocation Command M6

## Boundary

```text
rules runtime
  -> Output.invocations
  -> host / future Flow Runtime
  -> external side effect
```

The rules runtime evaluates conditions and produces business decisions. It does
not own host handlers and does not execute external calls.

## Runtime Behavior

For each selected hit:

1. Executor renders `invoke.args` using the compiled template AST.
2. Executor captures the source rule ID and matched fact bindings.
3. Executor appends an `Invocation` to the execution context.
4. `Output.invocations` returns the ordered commands to the caller.

## Output Shape

```json
{
  "name": "risk.notify",
  "args": { "orderId": "order-1" },
  "ruleId": "high_risk_order",
  "bindings": {
    "order": { "type": "order", "id": "order-1" }
  }
}
```

## Ownership

- Rules runtime: matching, template evaluation, command production.
- Host / Flow Runtime: dispatch, side effects, timeout, retry, idempotency, and
  failure handling.
- Expression functions remain pure and separate from invocation dispatch.
