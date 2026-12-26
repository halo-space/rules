# Change: Collapse construction entry points

## Why

Engine, Compiler and Flow Plan expose separate JSON and Value constructors,
then repeat each pair for explicit limits and cache use. The behavior is the
same after the input reaches the shared JSON boundary, so callers must choose
names that encode an implementation detail.

## What changes

- Accept `json::Source` inputs through `impl Into<Source>` at construction and
  validation boundaries.
- Replace Engine's JSON/Value constructor pairs with `build` and `build_with`.
- Replace cached constructor pairs with `build_cached` and `build_cached_with`.
- Let `Compiler::compile` and `Compiler::validate` accept text or `Value`.
- Replace Flow Plan's JSON/Value constructor pairs with `build` and `build_with`.
- Remove the old `from_json`, `from_value`, `compile_value` and
  `validate_value` public names without compatibility aliases.

## Non-goals

- Cache policy and limits do not change.
- Text duplicate-key checks and structured-value semantics do not change.
- Runtime execution, scheduling and graph validation do not change.
