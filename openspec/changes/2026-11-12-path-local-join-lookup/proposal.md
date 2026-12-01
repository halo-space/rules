# Path-local Join lookup

The internal incremental matcher currently evaluates every candidate in a path
for correlated equality predicates. Add an execution-state cache owned by each
path so eligible scalar and composite equality Joins select candidate handles
from path-local buckets before predicate evaluation.

This is an internal optimization. It preserves scan order, strict evaluation
and fallback behavior when a Join key cannot be indexed.
