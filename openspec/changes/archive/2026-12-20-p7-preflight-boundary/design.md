# Design

`Engine::check(facts)` converts the input and calls the same input validator
used immediately before rule matching. It reports invalid identities, duplicate
facts, fact count, per-fact bytes and aggregate input bytes. It does not compile,
match, run functions, execute actions or predict decision output.

`Runner::check(message)` applies the same first admission checks as a run. It
checks one initial pending branch and the serialized message against the Flow
limits, and attaches the entry node context to errors. It does not inspect
component behavior, fan-out, joins, execution steps, or completion counts.

`Engine::limits` and `Runner::limits` return immutable effective configurations.
Callers still own and can retain the `Limits` value used for construction.
