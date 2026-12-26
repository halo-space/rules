# Compare retained integers exactly

## Why

When a host enables `serde_json/arbitrary_precision`, adjacent integers
outside the signed and unsigned 64-bit range remain distinct in JSON.
Converting both to floating point can make equality, membership and joins
accept the wrong record. Longer integers can fail solely because no finite
floating value exists.

## What Changes

- Compare every retained integer by its exact value, including signed values
  that exceed 128 bits. Use the same numeric representation for indexes.
- Preserve mixed integer and finite floating comparison, short-circuiting,
  value budgets, scan fallback and source order.
- Exercise the precision feature in the external consumer and document
  the boundary between decoding and comparison.

## Impact

Expressions and joins may now exclude false matches and order large
integers correctly. No public API, dependency feature, literal grammar,
arithmetic, wire format or limit changes.
