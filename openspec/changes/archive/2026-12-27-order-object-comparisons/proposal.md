# Make object comparison independent of input key order

## Why

When a consumer enables serde_json preserve_order, a different insertion order can turn a mismatch into an evaluation error. This also affects rule membership and can change which actions run.

## What Changes

- Keep the complete key-set check before comparing values. Visit the matching fields in ascending decoded string order at every object depth.
- Apply the same rule to equality and all membership forms. Preserve array, operand and candidate order, short-circuiting and error context.
- Use a shared comparison stack and borrow field names only when neither map supplies sorted keys.

## Impact

No public API, JSON structure or budget changes. A caller that relied on insertion order to hide or surface a type error will now see the default map behavior in every feature configuration.
