# Exercise hostile inputs

## Why

Several hand-picked cases exercise limits. They do not cover mixed structures,
numeric expansion or the same input across validation, cache and preflight.
Invalid inputs must fail at the boundary without starting user code.

## What Changes

- Generate reproducible cases offline using only the existing test harness.
- Enforce both source and compact bytes on rule text before cache lookup.
- Check decimal literals against the expression evaluator's finite range.
- Apply the initial Flow buffer reservation to both preflight and execution.

## Impact

Keep existing APIs, codes, limit settings and default values. Tighten acceptance
when normalized rule text grows, a decimal literal is non-finite, or the first
message fits its individual limit but cannot fit in the buffer.
