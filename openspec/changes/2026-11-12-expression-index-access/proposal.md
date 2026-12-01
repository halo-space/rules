# Change: Add expression index access

## Why

Rules need to inspect arrays and JSON keys that are not valid Rust-style
identifiers. The expression parser currently supports only dot fields and
array literals.

## What changes

- Support numeric array indexes such as `order.items[0].price`.
- Support quoted object keys such as `payload["risk-level"]`.
- Return ordinary `null` for missing keys and out-of-range indexes, while
  `exists`, `is_missing`, and `is_null` preserve presence semantics.
- Keep equality Join lookup optimization limited to plain field paths; indexed
  paths use the correct scan evaluation path.
