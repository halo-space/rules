# Lazy values and input lifetimes

## Boundaries

The scope identifies JSON borrowed from immutable run inputs, including
subfields of a borrowed variable. Only such references can outlive a single
evaluation inside the same scope. Values borrowed from a local computation
cannot become references back into the slot table. Store those projections by
value. Keep computed values owned and retain the direct alias mapping.

Evaluate a source only when first requested. Check the reached path and
value before storing a successful result. Missing reads retain the current
null semantics. Keep the existing stack attribution for nested errors and
the original order of function calls, short circuits and argument charging.
The caller still owns returned results, array elements and function arguments.

Candidate replacement clears the initialized entries, including borrowed
ones. Prefix and action changes create fresh scopes. No references go into a
plan, a cache or a later run. Require safe Rust to enforce the two lifetimes.
Do not deduplicate by expression text, compare field contents or cache failures.
