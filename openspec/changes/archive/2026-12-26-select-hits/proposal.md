# Select hits by policy

## Why

Every execution currently sorts every hit. Only `all` needs the full order.
Sorting before `first`, `priority` and `unique` also moves bindings that will
never reach an action.

## What Changes

- Measure selection separately from matching and output on large hit sets,
  including ties, before changing the runtime.
- Exploit the matcher's declaration and binding order to avoid unnecessary
  sorting. Retain complete matching and limit checks for all policies.
- Verify decisions, explanation rows, observation order and first errors.

## Impact

No public API, JSON, limits, callbacks or Flow changes. Selection remains
between complete matching and the first hit notification.
