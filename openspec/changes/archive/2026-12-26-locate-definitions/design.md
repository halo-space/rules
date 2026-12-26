# Definition diagnostics

## Ownership

Both input forms already pass through the same bounded JSON normalization.
Track Serde segments when converting the normalized value to typed records.
Use the original JSON names and source indexes. For an absent required
member, inspect the containing record and its required keys. Do not parse
display messages. Keep unparseable input at `$`. Preserve distinct limit
names, typed causes, and existing phase, rule and node context.

## Rule compilation

Locate the outer definition, then qualify pattern and action errors under
their original rule and array position. Select the action by its tag before
decoding its fields so buffered enum decoding cannot lose the leaf. Do not
renumber disabled rules or replace more specific expression or template paths.
Read the tag without removing it. On ordered maps, removal can swap the
last key into the tag's position and change which field fails first.

When a count spans several rules, retain the first excess index while
counting the entire collection for the original limit diagnostic.

## Flow compilation

Use the original node and edge positions before graph reordering. Check
registration before factory calls. A host factory failure points at the
node configuration. A decision configuration can supply a more precise
relative field, and inline rule errors retain their own rule-relative path
as the nested source. Keep invocation errors free of definition paths.

## Transport

Add `path()` to Flow errors and snapshots. Serialize a path when present.
Keep execution snapshots without a definition path unchanged. Neither
framework performs recovery or transport.
