# Candidate selection and evaluation

The index uses the immutable prefix and the stage's memory to probe only
the required bindings. Keep probe work local to the stage. A single lookup
must not allocate a prefix table. Avoid repeated walks of wide prefixes for
multi-binding keys. Preserve key component order, original value limits,
type checks and the admission check for a false equality.

An empty slice means no candidates. A declined probe selects the full ordered
candidate list. Index construction keeps charging visits even when it declines
partway through. No probe charges an additional visit. Quantified patterns
continue to use ordered scans, retaining the first witness semantics.

Only a nonempty candidate list with a condition needs an expression scope.
Keep variable and alpha memo lifetimes, per-candidate resets, visit checks,
predicate order, error paths and binding emission unchanged. No changes to
public types, plan storage, wire formats or limits.

Compare timing and allocation separately with a host-only benchmark. Include
narrow and wide prefixes, multiple keys, a hit and fallback controls. Replay
existing behavior in both default and high-precision ordered JSON builds.
