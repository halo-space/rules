# cache Specification

## Purpose

Define caller-owned, bounded, thread-safe Plan caching without execution-state
leakage or implicit process-global behavior.
## Requirements
### Requirement: cache ownership is explicit

Only Compiler::compile_cached SHALL consult a caller-provided Cache. No process-global cache is permitted. Compilers with registered host functions SHALL bypass both lookup and publication for all definitions.

#### Scenario: Uncached construction remains independent

- **WHEN** a caller uses Engine::build, Compiler::validate or Compiler::compile
- **THEN** no cache is consulted

#### Scenario: Host registrations cannot leak

- **WHEN** two compilers bind different callbacks with the same name and use the same cache
- **THEN** each engine uses its own callback and the cache contents and recency remain unchanged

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

The Plan Cache SHALL maintain a total order of access without a finite recency counter. Touch and removal of the oldest entry SHALL take expected constant time per entry. Eviction SHALL preserve the order across any number of accesses.

#### Scenario: access follows the maximum clock value

- **WHEN** an access sequence spans the former u64::MAX clock boundary
- **THEN** the most recently touched entry survives and insertion removes the least recently touched entry

#### Scenario: Serialized concurrent touches

- **WHEN** multiple requests access the same cache
- **THEN** the lock establishes access order without timestamp ties or dependence on hash iteration order

### Requirement: Weighted plan admission

The cache SHALL bound total estimated bytes and entry count atomically. Each estimate SHALL include compact definition bytes and prepared value bytes. Admission SHALL evict in LRU order until both bounds fit.

#### Scenario: Oversized entry

- **WHEN** one plan exceeds the byte limit
- **THEN** the engine remains usable without inserting the plan or evicting other entries

#### Scenario: Concurrent insertion

- **WHEN** concurrent callers insert or reuse equivalent entries
- **THEN** each retained key is charged once and neither bound is exceeded

### Requirement: Cache can be fully invalidated

`rules::Cache` SHALL expose a clear operation that removes all entries and
resets its estimated byte count. The operation SHALL not affect Engine or Plan
instances that already own an `Arc` to a cached plan.

#### Scenario: Clear after a version switch

- **WHEN** a host clears the old cache after activating a new definition
- **THEN** `len()` is zero, `is_empty()` is true and `bytes()` is zero
- **AND** an Engine built before the clear can still execute

### Requirement: Removed plans are released after unlocking

The cache SHALL commit entry changes, recency and estimated byte accounting
under its existing mutex. It SHALL release removed plans and unused compiled
candidates outside that mutex on the calling thread.

#### Scenario: Clearing releases the last plan reference

- **WHEN** a caller clears the cache and a removed plan is destroyed
- **THEN** another caller can acquire the cache mutex during destruction
- **AND** no detached entry or charge remains visible

#### Scenario: Publication needs one or more victims

- **WHEN** capacity or estimated bytes require eviction
- **THEN** only the required LRU prefix is detached and the new entry is charged once
- **AND** removed plans are released after publication is visible

#### Scenario: Concurrent publication loses

- **WHEN** another caller has already published the same key
- **THEN** the existing plan becomes most recent and is returned
- **AND** the duplicate plan is released outside the lock without changing the charge

### Requirement: Bounded compact cache key encoding

Cached compilation SHALL generate the same canonical compact JSON digest
and byte count without retaining a full encoded definition. Already ordered
values SHALL share one compact encoding for admission and key generation.
Only admitted definitions MAY participate in cache lookup or publication.

#### Scenario: A hot definition is already ordered

- **WHEN** a caller supplies a normalized value or text with ordered keys
- **THEN** compact admission and digest generation share a byte stream with bounded scratch space
- **AND** the existing key, compile limits, cache charge and per-engine execution limits are preserved

#### Scenario: An insertion-ordered value needs normalization

- **WHEN** the supplied keys are out of order at any nesting level
- **THEN** the first excessive compact write is reported in original input order
- **AND** an admitted value shares its cache entry with the equivalent normalized definition

#### Scenario: Earlier input checks reject a candidate

- **WHEN** raw text size, decoding, depth or compact size rejects an input
- **THEN** cached and uncached compilers return the same first diagnostic
- **AND** cache contents, estimated bytes and recency are unchanged

### Requirement: Field declarations stay outside the plan cache

A compiler configured with host fields SHALL bypass cache lookup and
publication. A compiler without fields SHALL retain the existing cache path.

#### Scenario: Hosts share a cache

- **WHEN** a dynamic compiler has cached a definition and a configured compiler validates the same input
- **THEN** a cached plan cannot suppress a field error or alter shared entries or recency
- **AND** successful checked builds leave the cache unchanged as well
