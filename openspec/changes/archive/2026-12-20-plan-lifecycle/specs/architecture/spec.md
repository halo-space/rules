## ADDED Requirements

### Requirement: Plan switching is immutable and host-coordinated

The repository SHALL document that version switching builds a new immutable
Engine or Runner, activates it for new requests through a host-owned handle,
and lets already admitted requests finish with their original plan. The
framework SHALL not mutate an active Plan or provide a global plan registry.

#### Scenario: A host activates a new rule version

- **WHEN** the new definition builds and validates successfully
- **THEN** the host can atomically publish the new Engine for new requests
- **AND** requests already holding the old Engine continue using the old plan

### Requirement: Cache invalidation has explicit semantics

The rules Cache SHALL provide a full clear operation. Clearing a Cache SHALL
remove cached entries and reset its byte accounting without invalidating
Engine or Plan instances that already own their plan. A host requiring
selective invalidation SHALL replace its caller-owned Cache instance.

#### Scenario: A host clears an old cache

- **WHEN** the host calls `Cache::clear`
- **THEN** the cache is empty and reports zero cached bytes
- **AND** an existing Engine remains executable

### Requirement: Old plans have a drain boundary

The lifecycle contract SHALL assign request admission, active-handle swapping,
cancellation and draining to the host. The framework SHALL keep plan execution
local and SHALL not infer that a cache clear or version swap cancels old work.

#### Scenario: Old work is drained after a swap

- **WHEN** the host stops admitting requests to the old handle
- **THEN** it waits for admitted work to finish or applies its own cancellation
  policy before releasing the old handle
