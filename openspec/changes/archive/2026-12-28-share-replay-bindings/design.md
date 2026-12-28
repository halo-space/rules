# Host replay identity

## Decisions

- Inspect retained bindings in declaration order once per enabled rule. Resolve observer pairs by name because their iteration order is unspecified. Keep canonical name order for equality, hashing and serialized previews.
- Keep borrowed layouts and compact input indices in each batch. Reuse an immutable base for matching prefixes and keep a varying suffix per row. A new group may start when the prefix changes. Keep narrow rows cheap. No recursive chains, retained business values or global intern pool.
- Count every logical entry before retaining a row, including shared indices. Matching and selection on each side get independent limits of 1,000,000. Any capture failure invalidates the comparison.
- Preserve callback order and continue to align repeated identities by occurrence. Use the existing action association, report and execution path.

## Verification

Check sorted identity across layouts, prefix sharing, suffix changes, empty and single bindings, exactly full and overflowing batches, and host call counts. Compare CLI results byte for byte and measure whole process peak RSS, including unchanged engine and input costs.
