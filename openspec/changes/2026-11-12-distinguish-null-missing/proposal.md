# Change: Distinguish null and missing expression paths

## Why

Path evaluation currently returns JSON `null` for both an absent field and a
present field whose value is null. Rules cannot express a reliable presence
check.

## What changes

- Add `exists(path)`, `is_missing(path)`, and `is_null(path)` pure functions.
- Preserve ordinary path evaluation as `null` for compatibility within the
  early design, while the new predicates inspect path presence directly.
- Treat an existing field with JSON null as present and null; treat an absent
  field as missing and not null.

## Scope

This change covers expression evaluation and documentation. It does not add
optional chaining or object/index access syntax.
