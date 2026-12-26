## ADDED Requirements

### Requirement: Immutable message measurements preserve independent limits

Flow SHALL reuse a successful measurement only for the same immutable message
or its exact clone. Each caller SHALL enforce the current per-message ceiling,
staging budget, retained budget, pending and completion counts in their
existing order. A measurement SHALL NOT affect equality, debug output or
the wire representation.

#### Scenario: A message is reused under tighter limits

- **WHEN** a previously measured message is checked or run under a lower message ceiling
- **THEN** the failure matches a fresh copy including the first excessive write, node and step
- **AND** no preflight or previous runner grants capacity to a later execution

#### Scenario: Fan-out and staging

- **WHEN** multiple branches forward the same measured content
- **THEN** staging still counts every returned message and the retained budget charges each routed copy or completion

#### Scenario: Untrusted or assembled messages

- **WHEN** a message is decoded, rebuilt from its parts or assembled by a join
- **THEN** its own payload and metadata depth and compact byte size must pass before reuse
- **AND** unmeasured or rejected messages remain safe to discard on errors, cancellation or abandonment

#### Scenario: In-place deserialization

- **WHEN** a host enables Serde in-place deserialization and replaces a measured message
- **THEN** a successful decode starts with no previous measurement
- **AND** a failed decode cannot leave partially replaced data with a stale measurement
