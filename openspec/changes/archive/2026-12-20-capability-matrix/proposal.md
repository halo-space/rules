# Change: Unify capability documentation

## Why

The architecture and release documents describe the same runtime with different
levels of detail. Some historical "not implemented" statements now conflict
with the shipped Flow, observer, explanation, batch and resource-limit APIs.

## What changes

- Add one capability matrix as the canonical description of public support,
  host-owned responsibilities and planned work.
- Link the architecture and release documents to that matrix and align their
  current-scope sections with the implementation.
- Keep historical upgrade notes separate from the current capability claims.

## Non-goals

- No Rust API or runtime behavior changes.
- No new production monitoring, persistence, retry or messaging behavior.
- No claim that internal incremental matching is a supported public API.
