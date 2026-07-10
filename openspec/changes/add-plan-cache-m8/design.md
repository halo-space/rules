# Design: Plan Cache M8

## Ownership

`Cache` is a public handle owned by the caller. Clones share the same bounded
in-memory store. There is no global cache and `Engine` does not retain the
`Cache` after construction.

```text
JSON Rule IR
  -> parse JSON and derive Key
  -> Cache lookup
     -> hit: shared Arc<Plan>
     -> miss: Raw -> Typed -> Compiled -> Plan -> Cache insert
  -> Engine
```

`Engine::from_json` remains the direct, uncached path.

## Key

The internal key contains:

```text
rule_set_id + schema_version + BLAKE3(canonical JSON)
```

Canonical JSON recursively sorts object keys while preserving array order and
JSON scalar representations. This ignores insignificant whitespace and object
key order without treating different rule arrays or values as equal.

Identity fields are included for diagnostics and future targeted invalidation;
the content hash remains authoritative for content changes.

## Capacity and Eviction

The first implementation is an entry-bounded least-recently-used cache.
Capacity must be greater than zero. Reads refresh recency. Insertion evicts the
least recently used entry when capacity is exceeded.

The cache uses standard-library synchronization and does not expose locking as
a fallible part of the public API.

## Concurrency

Concurrent misses may compile the same definition more than once. Insertion is
atomic: if another thread inserted that key first, all callers receive the
already cached Plan. This keeps compilation outside the cache lock and avoids
serializing unrelated rule compilation.

## Boundaries

Cached:

- immutable `Arc<Plan>` values from successful compilation.

Never cached:

- invalid input or compilation errors;
- facts, `Context`, matcher hits, action state, or `Output`;
- observability spans or external invocation state.
