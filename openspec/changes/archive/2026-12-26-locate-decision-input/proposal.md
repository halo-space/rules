# Locate invalid decision inputs

## Why

A missing field in the second Fact currently gives the host a message about
the field but no array index. The generic Serde struct decoder also accepts
a positional array as a Fact. A host needs the actual input location, even
after forwarding the failure across a process boundary.

## What Changes

- Read decision inputs as arrays of named Fact objects. **BREAKING** Reject
  positional sequences previously accepted by the generic struct decoder.
- Reuse the optional Flow `path` field for paths rooted at the current node's
  `payload`. Preserve the original rule cause for errors after decoding.
- Identify the first excess Fact on count errors while preserving the limit.
- Document and test the public JSON contract. No new public types or fields.

## Impact

Only decision input failures gain runtime paths in Flow. Configuration paths,
other component errors and non-input rule failures retain their own semantics.
