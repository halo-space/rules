# Change: Harden execution contracts and runtime diagnostics

## Why

The rules engine has a sound stateless matcher, but production callers still
have limited control over output growth and limited context when compilation
or action execution fails. The execution contract also lives across several
documents instead of being represented by one explicit runtime result.

## What changes

- Define execution as an all-or-nothing operation: matching and actions are
  staged in an execution-local context and no partial decision is returned on
  failure.
- Add structured error location and resource metadata for rule, pattern, and
  action failures.
- Add aggregate compilation and output limits for rules, patterns, actions,
  facts, events, invocations, and serialized decision size.
- Expose deterministic execution statistics on `Decision` for explainability
  and operational measurement.
- Keep the public API small and make the new contract directly, without
  compatibility aliases.

## Scope

This change covers the root `rules` crate. It does not add stateful matching,
custom functions, retries, or concurrent flow scheduling.
