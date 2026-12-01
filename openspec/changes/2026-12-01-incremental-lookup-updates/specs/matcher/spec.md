## ADDED Requirements

### Requirement: eligible path lookups persist across lifecycle mutations

The incremental matcher SHALL retain a built equality lookup for its path and
pattern stage across insert, update, and retract operations. It SHALL update
only buckets for the changed Fact and SHALL preserve stable `FactHandle` order
inside every bucket.

#### Scenario: an inserted Fact extends an existing bucket

- **GIVEN** a built lookup for a path stage and a new Fact with a compatible
  key
- **WHEN** the Fact is inserted
- **THEN** its handle is added to the matching bucket in handle order
- **AND** existing buckets are retained

#### Scenario: an updated Fact moves between buckets

- **GIVEN** a built lookup and a live Fact whose key changes
- **WHEN** the Fact is updated
- **THEN** its handle is removed from the old bucket and added to the new bucket
- **AND** its original handle order is preserved

#### Scenario: a retracted Fact is removed from a bucket

- **GIVEN** a built lookup containing a live Fact
- **WHEN** that Fact is retracted
- **THEN** its handle is removed from the bucket
- **AND** unrelated bucket order remains unchanged

### Requirement: unsupported lookup shapes preserve scan semantics

The matcher SHALL preserve scan semantics when a lifecycle mutation cannot
produce a key compatible with a ready lookup. It SHALL disable that slot and
use the complete candidate list for subsequent propagation. The fallback SHALL
preserve matching results, strict error precedence, quantified witness order,
and resource accounting. The matcher MUST NOT use an incompatible bucket for
candidate selection.

#### Scenario: an update changes a numeric key to an object

- **WHEN** an indexed Fact is updated with a value that cannot produce the
  lookup key
- **THEN** the slot is disabled
- **AND** propagation continues through the ordered candidate list

### Requirement: lookup mutations are transactional

Lookup bucket changes SHALL commit together with the Memory mutation and
affected-path rebuild. If validation, propagation, or a resource limit fails,
the matcher SHALL restore the previous lookup buckets, slot state, Memory, and
derived path records exactly.

#### Scenario: a failed update rolls back a bucket move

- **GIVEN** a ready lookup and a valid live Fact
- **WHEN** the update causes propagation to fail
- **THEN** the old key bucket still contains the handle
- **AND** the new key bucket does not contain it
- **AND** a later snapshot equals the pre-update snapshot

### Requirement: lookup maintenance remains bounded and internal

Lookup maintenance SHALL inspect only built slots for paths affected by the
changed Fact type. It SHALL not add a public backend selector, lifecycle API,
or compatibility fallback to `Engine::execute`.

#### Scenario: an unrelated path has no lookup work

- **GIVEN** a lifecycle mutation changes one Fact type
- **WHEN** another path has no stage for that Fact type
- **THEN** its lookup slots are not inspected or rebuilt
