# Share replay bindings

## Why

The engine shares matching prefixes but halo-cases compare retains a full sorted map for every observed row. Two 1,000-hit batches with 256 bindings under first reached 29.2 MiB peak RSS locally, including both executions. The same replay with one binding used 4.6 MiB.

## What Changes

- Store binding names once per inspected rule and reuse shared fact indices in each replay batch.
- Keep complete logical identity, diagnostics, order, independent budgets and single execution.
- Compare process memory and output for the same host fixtures before and after the change.

## Impact

Only the host comparison tool, its tests and measurement documentation change. The observer, engine, report format and public API remain unchanged.
