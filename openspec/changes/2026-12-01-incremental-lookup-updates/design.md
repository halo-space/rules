# Design

`State` keeps one lookup slot per path and pattern index. A slot is created
lazily when propagation first requests an eligible equality lookup. A ready
slot owns candidate buckets keyed by the compiled current-field descriptors.
An insert appends its handle to the matching bucket, a retract removes the
handle, and an update moves the handle between buckets while preserving the
stable `FactHandle` order used by the matcher.

If an updated value cannot produce the ready index's scalar or composite key,
the slot becomes disabled and propagation falls back to the complete candidate
list. This keeps mixed JSON key shapes correct without rebuilding the entire
index. A later lifecycle operation may leave that slot disabled until a new
lazy build is explicitly requested by the state owner.

Lookup changes participate in the existing Memory and derived-record
transaction. Each successful bucket operation records an inverse operation.
When propagation or a resource check fails, inverse operations run in reverse
order after Memory is restored. A slot disabled because of an incompatible key
retains its previous index in the rollback record, so failure restores the
exact pre-operation state without cloning all buckets.

The mutation module updates only built slots whose path contains the changed
Fact type. Unbuilt slots remain lazy. Lookup candidate order, `max_visits`
accounting, strict errors, quantified witness order, and scan fallback remain
unchanged.
