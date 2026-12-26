# Reset only evaluated variables

## Why

A reused matching scope clears every variable slot when switching candidates,
even if short-circuiting skipped all reads. A large number of unrelated
declarations amplifies the cost of each candidate visit.

## What Changes

- Measure isolated resets and end-to-end joins before and after the change.
- Track initialized results within each scope and release them on a switch.
- Preserve lazy evaluation, alias identity, errors, budgets and host call order.

## Impact

- Affected specs: expression, performance
- Affected code: private variable storage, evaluator, tests and host measurements
- Public types, expression syntax and matcher accounting stay unchanged.
