# Share binding prefixes

## Why

Expanding a partial match clones its name-to-handle table for each candidate.
With a 64-name prefix and 1,024 candidates even first policy keeps more than
3 MiB of additional allocations live before selection.

## What Changes

- Share immutable binding prefixes across sibling rows within one execution.
- Keep full enumeration, failure order, counters and public ordering intact.
- Add a reproducible allocation and latency comparison and behavioral coverage.
