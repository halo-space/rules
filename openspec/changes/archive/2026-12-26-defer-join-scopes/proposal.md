# Defer join scopes until there are candidates

## Why

A prefix currently allocates its expression scope and variable slots before
the index tells the matcher whether a candidate can be visited. Thousands
of misses can allocate a large slot table thousands of times.

## What Changes

- Measure complete joins with empty, sparse and matching buckets.
- Resolve previous index keys from the binding row before building a scope.
- Keep ordered fallback, quantified witnesses, counters and errors unchanged.
