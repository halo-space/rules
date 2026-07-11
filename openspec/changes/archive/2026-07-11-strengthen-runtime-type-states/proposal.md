# Change: Strengthen Runtime Type States

## Why

The matcher currently encodes quantified matching mode as a boolean and lookup
readiness as a correlated `Option<KeyShape>` plus bucket collection. Both forms
permit combinations whose meaning depends on caller or implementation
conventions instead of the Rust type system.

The project should make these internal invalid states unrepresentable while
preserving the current public API and matching semantics.

## What Changes

- Represent quantified `exists` and `not` matching with a dedicated internal
  enum instead of boolean mode arguments.
- Represent an execution-local Join lookup as an explicit empty or ready state,
  with key shape and buckets owned by the ready state together.
- Keep `Option` where absence is independently valid, including lookup
  construction failure that intentionally selects ordered-scan fallback.
- Add project Rust guidelines that require deliberate type-state modeling and
  prohibit mechanical replacement of every boolean or `Option`.
- Add focused tests for explicit quantified modes and empty lookup behavior.

## Impact

- Affected code: internal runtime matcher implementation and unit tests.
- Affected documentation: project agent instructions, Rust guidelines, and
  OpenSpec project context.
- Public `Engine::from_json(...).execute(...)`, Canonical JSON Rule IR,
  matching order, short-circuiting, errors, limits, fallback, and output do not
  change.
- No compatibility aliases or transitional representations are introduced.
