# Check nested array assignments

## Why

A declared array of number arrays accepts `[['x']]` because assignment checks discard each nested literal's element type. The same loss affects variables that still carry precise hints for indexed reads.

## What Changes

- Reuse the compiler's per-element hints for assigned literals and variable references.
- Compare known rows with the corresponding declared element types in source order.
- Preserve expression validation, dynamic inputs and existing error locations.

## Impact

- Affected spec: validation
- Affected code: rule field inspection and consumer tests
- No changes to public types, JSON, evaluator, Flow scheduling or host functions.
