# Cache critical section

## Evidence

Use an independent release-mode host example. The cache is the sole owner of
the victim plan. Signal a ready reader when the allocation for the victim's
borrowed plan ID is freed. The host allocator only compares addresses and
signals with atomics. It never delays the writer or reads freed memory.
Report the elapsed time of a concurrent cache query and a small compilation
in separate runs. Record the writer duration and overlap as well. The public
calls include scheduling and normal work, not just mutex acquisition.

## Ownership

Clear swaps out the whole state. Publication resolves an existing key or admits
a new entry under the same lock as victim selection, recency and accounting.
Ownership of removed plan references passes to the caller until the guard has
been released. Unused candidates are also released outside the mutex. Keep
the common single-victim case allocation-free for temporary retirement storage.
No background worker, shared garbage queue or second lock is introduced.

## Invariants

A hit touches the existing plan. Oversized entries bypass admission. Evict the
oldest entries until both bounds fit. Existing engines survive removal. Once
the lock is released another request may populate the cache while the earlier
caller finishes releasing its own references. The cache byte count covers only
retained entries, not memory waiting for destruction.
