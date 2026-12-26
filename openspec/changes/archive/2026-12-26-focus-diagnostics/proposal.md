## Why

Every rules execution scans declarations again and copies IDs even for discarded hits. Explanation prepares rows before admission and sorts them. Flow builds a second log while translating invocation indexes to names.

## What Changes

- Keep Stats as the deterministic summary, Observer as synchronous notifications, and explanations as optional history from one run.
- Borrow plan metadata, derive counters from existing data and collect reached rows lazily.
- Reuse Flow names and avoid building observer calls or explanation records when absent.
- Verify equivalence and record reproducible host-side comparisons.

## Impact

Internal rules and Flow runtime changes only. Public APIs, ordering, resource limits, wire fields and callback timing remain unchanged.
