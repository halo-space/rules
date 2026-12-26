# Change: Define plan lifecycle boundaries

## Why

`Engine`, `Plan` and `Runner` are immutable and safe to reuse, but the
repository does not state how a host should switch versions, invalidate cached
plans or drain requests using an old plan. Without that contract, a hot update
can accidentally mutate shared state or stop a request before its old plan has
finished.

## What changes

- Add an explicit cache clear operation for full invalidation.
- Document an immutable version-switch contract for rules and Flow.
- Define cache replacement, atomic activation and old-plan draining as host
  lifecycle steps.
- Add regression coverage that clearing the cache does not invalidate an
  existing Engine.

## Non-goals

- No mutable Engine, Plan or Runner.
- No global active-plan registry or built-in hot-update coordinator.
- No request persistence, retry, idempotency or message delivery behavior.
