## Context

The Network currently stores all derived records in four State-wide maps. An
affected-path checkpoint uses rule identity predicates to extract selected
records, which avoids rebuilding unrelated paths but still visits the complete
global maps and every reverse-dependency handle. This ownership shape also
forces later path-local lookup work to coexist with global transaction scans.

M9.4.7 requires overflow-safe accounting at collection ownership boundaries.
The current dependency total recomputes two unchecked sums, and Memory update
moves the prior Fact before confirming that its revision can advance.

## Goals / Non-Goals

**Goals:**

- Make checkpoint and restore work proportional to selected paths and their
  records.
- Preserve canonical matching, stable handles, exact rollback, and aggregate
  live-state limits.
- Close dependency and revision overflow paths without compatibility layers.
- Add coverage that exercises unrelated derived state and earlier-candidate
  retract behavior.
- Keep modules and function names aligned with their primary responsibility.

**Non-Goals:**

- Persistent equality or range Join lookup.
- Fine-grained prefix invalidation inside an affected path.
- Shared cross-rule nodes, Phreak segments, Agenda, or truth maintenance.
- Production matcher replacement or public lifecycle APIs.
- Flow orchestration.

## Decisions

### 1. Store derived records per path

State owns a source-ordered vector with one derived-record container for each
Network path. Each container owns that path's evaluations, frontiers, Alpha
results, and reverse dependencies. Keys retain rule identity where canonical
ordering and diagnostics already depend on it, but no transaction searches by
rule identity.

An affected-path checkpoint stores only `(PathId, records)` pairs selected from
the immutable Fact-type topology. Taking, discarding, and restoring a checkpoint
touch those pairs directly. An unrelated Fact type produces an empty checkpoint
without traversing any derived record.

This boundary is also the future owner for path-local Join indexes, but M9.4.9
does not add them.

### 2. Maintain aggregate usage explicitly

State maintains exact live counts for evaluations, frontiers, and dependency
links. Before a record grows live state, checked arithmetic calculates the next
aggregate usage and validates it against Limits. Replacing an existing record
does not consume another evaluation or frontier unit.

Each path dependency index maintains its own exact link count. Checkpoints carry
their aggregate usage, so removing or restoring selected paths updates State
usage with checked subtraction or addition and never scans unrelated paths.
Internal count disagreement is reported as an invariant error rather than
wrapped, truncated, or silently repaired.

### 3. Make revision advancement a precondition

Memory update first resolves the live slot and computes `checked_add(1)` from
the current revision. Only after both succeed does it move the prior Fact and
commit the replacement. Revision overflow returns a typed internal update
failure while leaving the slot, type index, and revision unchanged.

State maps a revision overflow to `ResourceLimitExceeded`; a missing or dead
handle remains an internal invariant error. Neither path exposes partial
mutation.

### 4. Keep transaction orchestration in mutation

The mutation module continues to own load, insert, update, retract, checkpoint
selection, and rollback orchestration. Its helper is named
`rebuild_or_rollback` because it either retains the newly rebuilt selected paths
or restores the checkpoint and Memory undo value. Propagation and snapshot
policy remain outside this file.

### 5. Exercise real unrelated paths

Correctness tests construct multiple unrelated rules with populated Alpha,
frontier, and dependency records, then mutate one selected path and verify the
others retain their records and rebuild counts. Criterion adds a series that
keeps the affected order path constant while increasing unrelated rule paths
and their Facts.

Quantified differential coverage explicitly retracts an earlier candidate that
precedes the current witness or strict error and compares the Network snapshot
or error with ScanOracle.

## Risks / Trade-offs

- **Aggregate counters can drift from containers.** -> All growth and checkpoint
  transitions are centralized and focused tests verify counts across success and
  rollback.
- **A complete affected path is still replayed.** -> This change removes only
  cross-path transaction scans; path-local Join lookup remains the next measured
  optimization.
- **More containers add small per-rule overhead.** -> Empty path containers are
  bounded by compiled rule count and replace repeated full-map partitioning.

## Migration Plan

1. Strictly validate this change.
2. Introduce per-path record containers and aggregate usage.
3. Update propagation and snapshot access to use the active path container.
4. Replace predicate-based extraction with direct path checkpoints.
5. Fix dependency and revision overflow handling.
6. Add preservation, differential, overflow, and benchmark coverage.
7. Run complete Rust and OpenSpec verification.

## Open Questions

None. Join lookup ownership is intentionally prepared but deferred.
