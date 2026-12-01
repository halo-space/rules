# Design

`rebuild_paths` owns a temporary ordered set of `(PathId, pattern_index,
prefix)` states. Once an entry's inserted Fact has been consumed, `walk` checks
this set before descending further. A state is skipped only after the entry
position, so the insertion-specific candidate restriction is still evaluated
at its designated Pattern. Quantified stages do not add handles to prefixes;
their settled frontier already captures the shared state, so the same
downstream prefix is also safe to visit once.

The set is discarded after each path rebuild and is not part of live State or
rollback records. Candidate evaluation and frontier storage remain unchanged.
