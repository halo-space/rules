# Share fixed Flow route declarations

## Why

A plan currently allocates a full route map and clones every label for every node, even when hundreds of nodes share a bound handler and only one route is wired per node. Inspection repeats this work for temporary maps.

## What changes

- Measure the current build and preview costs with a fixed graph and different handler widths.
- Share fixed route declarations, store node-specific wiring separately and use the same checks during preview.
- Keep factory routes local and preserve rejection order, fan-out order, exits, observation and public APIs.

## Impact

Flow compilation, plan storage, dispatch, tests and host benchmarks. No changes to input limits, registration contracts or serialized output.
