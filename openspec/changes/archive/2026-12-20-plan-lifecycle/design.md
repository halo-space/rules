# Design

The host owns an active immutable handle. It builds and validates a new
`Engine` or `Runner`, atomically activates the new `Arc` for new requests, then
drains handles that were admitted with the old version. Existing requests keep
their old immutable plan until the request returns or is cancelled. A plan is
never mutated in place.

Rule cache keys already include the canonical definition hash and compilation
limits. A changed definition therefore creates a different entry. The new
`Cache::clear` operation removes all cached entries for a full invalidation.
Selective invalidation is done by replacing the caller-owned Cache instance.
Clearing or replacing a cache does not affect an Engine that already owns its
`Arc<Plan>`.

The framework does not track active requests. The host supplies the handle
lease, swap and drain mechanism that matches its executor and delivery model.
