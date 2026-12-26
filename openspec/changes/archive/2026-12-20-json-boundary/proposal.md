# Change: Unify JSON boundary

## Why

The public `json::parse` and `json::normalize` functions expose different input
forms and different error types. Flow must combine a serde error from `parse`
with a rules error from `normalize`, which duplicates boundary mapping and makes
callers choose an implementation detail.

## What changes

- Add one public `json::decode` entry that accepts text or an owned JSON value.
- Apply duplicate-key checking, depth checking, recursive object ordering and a
  compact-byte limit in that entry.
- Return the rules error type for every failure.
- Remove the public `json::parse` and `json::normalize` names.
- Keep compiler-specific preparation private to the rules crate.

## Non-goals

- Rule schema validation remains in the compiler.
- Flow graph validation remains in the Flow crate.
- No changes to JSON field names, duplicate-key behavior or resource limits.
