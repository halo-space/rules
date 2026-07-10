# Change: Add Plan Cache M8

## Why

Building an `Engine` parses, validates, normalizes, and compiles the complete
JSON Rule IR. Applications that repeatedly load the same rule definition need
to reuse the immutable Plan without introducing process-global state.

## What Changes

- Add a caller-owned, thread-safe, bounded in-memory `Cache`.
- Add `Engine::from_json_cached` while preserving `Engine::from_json` as the
  uncached construction path.
- Key entries by rule-set identity, schema version, and a canonical JSON content
  hash.
- Cache only successfully compiled immutable Plans.
- Keep execution state and output outside the cache.

## Impact

- Callers explicitly control cache lifetime and sharing.
- Semantically identical JSON objects with different whitespace or object-key
  order share one Plan.
- Runtime execution semantics and the existing `execute` API do not change.
