# Borrow facts during preflight

## Why

Checking an existing fact or group currently consumes it. A caller that wants
to execute the same input must rebuild or clone it, even on early rejection.

## What Changes

- Accept a borrowed fact, slice, vector or fixed-size array in the existing
  single and lazy batch checks. Keep custom and owned inputs working.
- Retain one slice validator for both checks and execution.
- Keep ownership, error priority, host conversion paths and batch laziness
  explicit. Leave execution and Flow inputs unchanged.

## Impact

Only the rules preflight bound widens. No new engine methods, rule fields,
limits, error codes or dependencies are required.
