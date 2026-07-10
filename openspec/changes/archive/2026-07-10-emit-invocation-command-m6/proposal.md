# Change: Emit Invocation Command M6

## Why

`invoke` is part of the JSON Rule IR, but executing host handlers inside the
rules runtime mixes deterministic rule evaluation with external side effects.
The boundary should stay explicit while the project is still early.

## What Changes

- Render `invoke.args` during rule execution.
- Append a directed command to `Output.invocations`.
- Include command name, rendered args, source rule ID, and matched fact bindings.
- Keep host function registration and external side effects out of `Engine`.

## Impact

- `Engine` owns only the compiled Plan.
- Rule execution remains deterministic with respect to external systems.
- A host application or future Flow Runtime can consume invocation commands and
  implement timeouts, retries, idempotency, and failure policy.
