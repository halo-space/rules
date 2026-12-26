# Locate errors in rule and Flow definitions

## Why

An object in `rules[0].rank` currently produces only `$`. Flow definition
errors have no path in the live error or its transport snapshot. A host
cannot highlight the field without interpreting human-readable messages.

## What Changes

- Locate typed fields, missing and unknown keys, and array elements in
  normalized definitions. Preserve existing expression and template paths.
- Add optional definition paths to Flow errors and snapshots, including
  graph references and nested decision configuration.
- Verify both input forms and serialized snapshots with external consumers.

## Impact

Definition formats, error codes and execution semantics stay unchanged.
Update consumers of Flow error snapshots to read the optional `path` field.
