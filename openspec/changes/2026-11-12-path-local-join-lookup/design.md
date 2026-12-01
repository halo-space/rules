# Design

`State` keeps a transient lookup cache keyed by `(PathId, pattern_index)`. A
cache entry is built from the current live Facts and the compiled lookup
descriptors for that stage. It owns candidate buckets and is invalidated when
the corresponding path is rebuilt, so update, insert and retract never reuse
keys from an older Memory revision.

Candidate handles are returned in Memory order. A path uses the lookup only
when every candidate can produce a homogeneous scalar or composite key;
otherwise it falls back to the existing full candidate scan. Lookup creation
does not change predicate evaluation, candidate visit accounting, short circuit
ordering, or error precedence.
