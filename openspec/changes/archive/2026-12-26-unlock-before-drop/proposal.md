# Release removed plans outside the cache lock

## Why

Clearing entries, evicting one or more victims and losing a concurrent
publication can all drop the final plan reference under the cache mutex.
Unrelated requests may then wait for a large payload or rule tree to be freed.

## What Changes

- Measure overlapping cache access and compilation before modifying the cache.
- If destruction blocks readers, detach plans while updating LRU and bytes
  atomically, then release them on the same thread after unlocking.
- Check final-reference destruction deterministically and compare the same
  host workload before and after.

## Impact

No changes to public signatures, cache keys, host function bypass, byte
estimates, compilation outside the lock, version isolation or engine lifetime.
