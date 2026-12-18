# Design

Borrow the prepared payload map. Resolve each expression against payloads,
visible bindings and vars without materializing their union. Keep declaration
order, the current pattern's temporary scope and validation order intact.

The scan path owns the incoming dense fact vector and a type index.
Incremental slots store their own revision and support rollback. The
incremental backend has private bounds for evaluations, frontiers and
dependency links, retaining the old defaults and boundary tests.

Reproduce the 300-rule workload before and after. Count storage for fact slots
and revisions apart from data and type indexes. Benchmark mutex wait and
operation latency using identical prebuilt cache entries with different
capacities, hit ratios and thread counts. If eviction cost dominates, adopt
a linked LRU, preserving weighted admission and testing access across the
former counter boundary without storing a redundant counter.

Compare ordered groups and a bounded sliding window on identical timed jobs.
Check output order, starts before failure, cancellation, staging and step
limits. Keep group admission unless the alternative preserves failure behavior.
No benchmark metrics are added to runtime output.
