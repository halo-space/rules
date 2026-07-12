## Why

M9.4.8 stopped rebuilding unrelated rule paths, but its transaction checkpoint
still partitions global evaluation, frontier, Alpha, and dependency maps by
scanning every retained record. Mutation cost can therefore remain proportional
to all derived state when many unrelated rules are present, and the current
unrelated-Fact benchmark cannot reveal that cost because it adds Facts without
adding unrelated rule paths.

The post-implementation review also found unchecked aggregate dependency
arithmetic, a revision-overflow path that removes the prior Fact before update
failure is known, a missing quantified earlier-candidate retract differential,
and an ambiguous transaction-finalization function name.

## What Changes

- Give every compiled rule path its own evaluation, frontier, Alpha, and
  dependency records so transaction checkpoints move only selected path
  containers.
- Maintain exact aggregate live-state usage without rescanning unrelated paths,
  and make all dependency accounting overflow-safe.
- Check revision advancement before moving the prior Fact so failed updates are
  atomic even at the revision boundary.
- Add unrelated-rule-path scaling and preservation coverage, a quantified
  earlier-candidate retract differential, and focused overflow tests.
- Rename the mutation transaction helper to state its rebuild-or-rollback
  responsibility.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `architecture`: Derived state is physically owned by rule path rather than
  partitioned from global maps during each transaction.
- `matcher`: Update and retract preserve quantified canonical ordering for both
  earlier-candidate update and retract changes.
- `performance`: Unrelated scaling includes real unrelated paths and retained
  derived records.
- `resource-limits`: Aggregate dependency accounting and Memory revision
  transitions fail without overflow or partial mutation.

## Impact

- Internal `runtime/network` state ownership, checkpointing, snapshot access,
  propagation storage, tests, and Criterion fixtures change.
- `Engine::execute` remains on the scan matcher; no public stateful API, backend
  selector, compatibility alias, Join lookup, or Phreak behavior is added.
- The paused `flows` crate and its OpenSpec remain outside this change.
