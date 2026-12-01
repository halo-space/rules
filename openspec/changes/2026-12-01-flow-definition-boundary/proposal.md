# Harden Flow definition input boundaries

Make Flow plan compilation reject oversized or ambiguous JSON definitions before
component factories run. This keeps the public `Limits` contract finite and
makes duplicate object keys an explicit input error at every nesting level.

The change is limited to the `flows` definition boundary. It does not alter
the component contract, routing semantics, or the rules engine JSON policy.
