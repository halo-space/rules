# Change: Simplify duplicate public execution entry points

## Why

The rules crate exposes free `evaluate` helpers that only construct an
`Engine` and immediately execute it. The same operation is already expressed by
the primary `Engine::from_json*` and `Engine::execute` APIs. Keeping both paths
widens the surface and makes documentation and future limits harder to keep
aligned.

## What changes

- Remove the duplicate root `evaluate` and `evaluate_with_limits` functions.
- Keep `Engine` as the single rules compilation and execution entry point.
- Preserve distinct text, value, cached, and explicit-limit construction paths.
- Document why Flow extension points and the shared JSON boundary remain
  public.

## Scope

This change only reduces the rules execution surface and updates consumers and
API documentation. It does not change rule semantics, limits, caching, Flow
components, or JSON contracts.
