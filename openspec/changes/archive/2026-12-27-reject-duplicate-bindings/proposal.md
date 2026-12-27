# Reject duplicate binding names

## Why

The default ordered-map deserializer silently replaces an earlier fact
reference when a name repeats. Escaping the second spelling can hide that
the same match or command has been assigned two identities.

## What changes

- Check each decoded name as it enters a matched or command binding map.
- Preserve the input location, the binding name, and the enclosing decision
  field and array index for path-aware consumers.
- Verify unchanged serialization and independent binding maps with external
  consumers, including precision and insertion-order configurations.

## Impact

Only malformed result records change. No new public types, dependencies,
schema fields, evaluation behavior, or changes to business JSON decoding.
