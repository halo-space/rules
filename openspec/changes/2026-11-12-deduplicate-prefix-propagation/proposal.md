# Deduplicate incremental prefix propagation

The incremental matcher already deduplicates stored evaluations, but a rebuild
can still walk the same downstream prefix repeatedly when different insertion
positions converge on it. Track downstream path states during one rebuild so a
prefix is propagated once while preserving the existing evaluation records,
frontier transitions, ordering and error semantics.
