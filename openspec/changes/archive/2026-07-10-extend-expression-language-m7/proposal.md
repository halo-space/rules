# Change: Extend Expression Language M7

## Why

The current expression engine supports paths, comparisons, and boolean logic.
Decision tables and richer business rules also need arithmetic, membership,
arrays, and a small set of deterministic utility functions.

## What Changes

- Add numeric `+`, `-`, `*`, `/`, and `%` operators.
- Add unary numeric negation.
- Add array literals and `in` / `not in` membership operators.
- Add built-in pure functions for strings, lists, and RFC 3339 timestamps.
- Keep function execution internal, deterministic, and separate from `invoke`.

## Impact

- Rule conditions and action templates can express common calculations and
  membership checks without host callbacks.
- No public function registry or external side-effect API is introduced.
- Existing expression precedence remains compatible with the documented
  grammar.
