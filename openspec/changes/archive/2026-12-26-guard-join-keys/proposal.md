# Preserve expression limits during Join lookup

## Why

An indexed equality can exclude a candidate whose key is too large to read,
or skip a false comparison that exceeds the runtime value budget. The same
condition through a quoted field path then reports a different outcome.

## What Changes

- Require both operands and any skipped false result to fit the per-value budget.
- Use ordered evaluation if a candidate key or a previous binding cannot be
  safely indexed. Preserve lazy evaluation and the original error location.
- Record indexed and fallback work using the existing visit budget.

## Impact

A non-match can now expose a previously missed evaluation error. Public
types, JSON fields, lookup eligibility, run limits and plan caching stay
unchanged. No host code runs as part of building or probing an index.
