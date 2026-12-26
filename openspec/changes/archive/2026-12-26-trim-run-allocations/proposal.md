# Reduce measured execution allocations

## Why

On the resource workload, scanning 256 facts without a hit takes 258 more
allocator calls than executing an empty plan. Matching 126 orders adds 1,023
calls. A single terminal Flow also allocates scheduler storage for just one
item. All measurements include the original host input construction.

## What Changes

- Limit temporary expression and binding storage for common small cases.
- Avoid queue and completion over-allocation on linear Flow paths.
- Compare allocation calls, peak live bytes, process RSS and latency against
  a saved build on the same machine, and verify independent workloads.

## Impact

No public API, report schema, dependency, budget, dispatch or diagnostic
changes. Keep only measured improvements. Measurement stays with the host.
