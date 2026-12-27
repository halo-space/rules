# Design

## Lifetime

Keep the compiled source index and names immutable. A scope starts without
heap storage for variables. Looking up a name, suspending a dependency or
skipping a branch cannot allocate a result slot. Store only a successful
source value, after the existing retention check. A dependency can finish
before its reader, so the first stored value may have any source index.

## Storage

Keep one result with its source index inline. Additional storage must keep
all published values at stable addresses while the evaluator borrows them.
Use safe single-assignment cells and direct source lookup for large read
sets. Compare sparse cases and dense controls before settling the layout.
Do not resize or move an already borrowed result. Reset initialized values
and the byte charge when switching candidates, reusing allocated capacity.
Scopes never share results across prefixes or actions.

## Selected layout

One inline result removes the allocation for the zero and one source cases.
For rules with more than eight sources a short table takes the next seven
results in write order. The ninth source creates a direct table. Smaller
rules use a direct table on the second write. Previously borrowed values
stay in place. Reuse the order column of the direct table to clear only
written entries on candidate changes.

A single deferred direct table still allocated all 1,024 entries on two
reads. A paged prototype avoided the ninth-write transition but added 2,048
allocations across 128 fully read scopes. The selected layout adds 128 in
that workload. The threshold and both layouts are private to the evaluator.

## Measurement

Compare identical release host programs against the pre-change tree and
the optimized tree. Measure complete joins over nonempty buckets and
assignments after setup. Separate allocator accounting from latency. Vary
source counts, skipped branches, a high-index single read, partial reads
and all reads. Track visits and updates. Also exercise existing repeated
candidate switches. Timings are observations, not CI thresholds.
