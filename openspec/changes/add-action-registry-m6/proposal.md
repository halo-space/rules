# Change: Add Action Registry M6

## Why

`invoke` actions are part of the JSON Rule IR, but M5 only validates their
shape and rejects execution when no registry exists. Rules need a controlled way
to call host-provided business actions without exposing arbitrary functions.

## What Changes

- Add an action registry owned by `Engine`.
- Add `Engine::action(name, handler)` as a chainable registration API.
- Execute registered `invoke` actions synchronously.
- Render `invoke.args` templates before calling the handler.
- Record handler output in `Output.invocations`.
- Keep unregistered `invoke` actions returning `InvokeActionNotRegistered`.

## Impact

- Existing `Engine::from_json(...).execute(...)` usage remains unchanged.
- `invoke` becomes usable for whitelisted host actions.
- Async actions, retries, timeout policy, and action error policy remain future
  work.
