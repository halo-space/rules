# cache Specification

## Purpose

Define caller-owned, bounded, thread-safe Plan caching without execution-state
leakage or implicit process-global behavior.
## Requirements
### Requirement: cache ownership is explicit

The engine SHALL use a caller-provided `Cache` only when constructed through
the cached construction API and SHALL NOT use process-global cache state.

#### Scenario: uncached construction remains independent

- GIVEN valid JSON Rule IR
- WHEN two engines are built with `Engine::from_json`
- THEN both are compiled without consulting a `Cache`

### Requirement: equivalent JSON shares a Plan

The cache SHALL identify JSON Rule IR by rule-set identity, schema version, and
canonical JSON content.

#### Scenario: formatting and object key order differ

- GIVEN two valid documents with equal JSON values
- AND their whitespace and object key order differ
- WHEN both are loaded through the same cache
- THEN the second load is a cache hit

### Requirement: cache is bounded

The cache SHALL evict the least recently used entry when insertion exceeds its
configured positive capacity.

#### Scenario: recent entry survives eviction

- GIVEN a cache at capacity
- AND one entry is read more recently than another
- WHEN a new Plan is inserted
- THEN the least recently read entry is evicted

### Requirement: execution state is isolated

The cache SHALL store immutable Plans only and SHALL NOT store execution state
or decision.

#### Scenario: engines share a Plan

- GIVEN two engines loaded from one cached definition
- WHEN they execute with different facts
- THEN each execution produces decision only from its own facts

### Requirement: failures are not cached

Invalid JSON or failed rule compilation SHALL return an error and SHALL NOT
create a cache entry.

#### Scenario: invalid rule is retried

- GIVEN an invalid rule definition
- WHEN it is loaded through a cache more than once
- THEN every load validates the input and returns an error
- AND the cache remains empty

### Requirement: cache recency remains deterministic at clock exhaustion

The Plan Cache SHALL preserve least-recently-used ordering when its internal
recency clock reaches `u64::MAX`.

#### Scenario: access follows the maximum clock value

- **WHEN** a cache access occurs while the recency clock is `u64::MAX`
- **THEN** existing entries are rebased in recency order before the new access
- **AND** insertion evicts the least recently used entry

#### Scenario: equal recency values are resolved stably

- **WHEN** rebasing encounters entries with equal recency values
- **THEN** the ordered cache key determines their order
- **AND** eviction does not depend on `HashMap` iteration order
