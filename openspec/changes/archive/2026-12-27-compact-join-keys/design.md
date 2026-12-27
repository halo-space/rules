# Design

## Compilation

Only the maximal leading sequence of safe direct path equalities contributes
to an index. Identity includes the current path, previous binding and
previous path, after orienting the operands. Keep the first occurrence.
The predicates consumed by expression evaluation remain untouched.

## Stage storage

Keep the scalar path for one component. During composite construction,
check each original value against its bounds and each kind against the
first candidate. Stream canonical keys in order to a per-index randomized
hash. Keep a digest and ordered handles for each bucket. Re-read the
representative candidate from immutable execution memory and compare all
canonical components before appending or returning a bucket. A collision
cannot select extra candidates or consume extra visits. Keep only stage
metadata and reusable row scratch proportional to width. No long numeric
string needs to survive the construction of a composite bucket.

The existing transitive hashbrown table can supply the entry and search
operations with explicit equality, avoiding a custom collision container.
Do not expose implementation dependencies in the public API.

## Safety

Check the false result and original scalar encodings before exclusion.
Unsafe candidates abandon the stage index at the original visit. Unsafe
prefixes decline only their own probe. Preserve empty stages, full predicate
checks, witness scans, host calls and error order. All matching state ends
with the stage. Never drop columns, use hash equality alone, or fall back
merely because a key is wide.

## Validation

Include forced collisions, repeated and reversed pairs, independent paths,
same-path joins to multiple bindings, failed probes and visit boundaries.
Use the same prebuilt inputs and allocator on both revisions.
