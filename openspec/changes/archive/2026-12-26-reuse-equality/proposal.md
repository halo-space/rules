# Reduce repeated equality allocations

## Why

Even a scalar comparison creates a traversal stack. Searching an array repeats
this cost for each visited element. The membership operator and the list
builtin also maintain separate search loops.

## What Changes

- Measure execution with fixed scalar, list and nested inputs before changing the evaluator.
- Defer traversal storage until a composite needs it and reuse it during one search.
- Share the ordered search across membership operators and the builtin.

## Impact

No new public API, runtime counters, dependencies or changes to expression results.
