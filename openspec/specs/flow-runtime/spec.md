# flow-runtime Specification

## Purpose

Define the serialized message-size boundary for bounded, in-memory Flow runs.
## Requirements
### Requirement: Flow messages have a bounded serialized size

Flow execution SHALL apply `Limits.max_message_bytes` to the serialized JSON
representation of every `Message`, including its payload and metadata.

#### Scenario: oversized entry message

- **WHEN** a run starts with a message whose serialized size exceeds
  `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`
- **AND** the entry component is not executed

#### Scenario: component grows a message beyond the limit

- **WHEN** a component returns a message whose serialized size exceeds
  `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`
- **AND** the oversized message is not queued or recorded as a completion

#### Scenario: message at the exact boundary

- **WHEN** a message's serialized size equals `max_message_bytes`
- **THEN** the message passes the message-size check
- **AND** normal route or completion handling continues

#### Scenario: metadata participates in the boundary

- **WHEN** payload and metadata together exceed `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`

### Requirement: graph edges are unique

Compilation SHALL reject duplicate source, route and target triples before factories run.

#### Scenario: legal fan-out

- **WHEN** a source route points to two distinct targets
- **THEN** both execute in edge order

### Requirement: retained message bytes are bounded

Flow SHALL enforce max_buffer_bytes on the sum of serialized queued, admitted, joining and completed messages including metadata. The runner SHALL charge all targets before cloning and release an admitted input at its turn in FIFO dispatch order. The group staging bound is separate and takes precedence if combined replies exceed it.

#### Scenario: combined messages exceed the limit

- **WHEN** individually valid messages exceed the aggregate budget
- **THEN** the run fails with a contextual resource limit error before retaining those messages

#### Scenario: pending siblings are admitted together

- **WHEN** dispatch of the first result would exceed the budget with later sibling inputs still charged
- **THEN** the runner rejects the dispatch as it would in serial order

### Requirement: indexed routes and explicit exits

The compiler SHALL index each node's declared routes and retain target order. A missing route declaration SHALL remain an error. With strict enabled every declared route SHALL have targets or be named in the node's unhandled list. The compiler SHALL reject duplicate, unknown or connected entries in that list. Strict defaults to false.

#### Scenario: intentional exit

- **WHEN** a component emits a declared route listed as unhandled without a target
- **THEN** the branch produces an Unhandled completion, distinct from explicit Complete

#### Scenario: missing connection

- **WHEN** strict is true and a declared route has neither a target nor an explicit exit
- **THEN** plan construction fails with the source node and route

#### Scenario: default mode

- **WHEN** strict is absent and a declared route has no target
- **THEN** emitting it still produces an Unhandled completion

#### Scenario: interleaved routes

- **WHEN** several edges for a route are interleaved with other routes
- **THEN** dispatch selects only the requested route in definition order

### Requirement: Function registration

The registry SHALL accept reusable async callbacks with declared routes and borrowed invocation context. Function and factory registrations SHALL share kind validation, route contracts and runtime diagnostics.

#### Scenario: Function and factory use the same kind

- **WHEN** the second registration is attempted
- **THEN** it fails with DuplicateComponent and the original binding remains usable

#### Scenario: Configured function

- **WHEN** a function node supplies config other than omitted, null or an empty object
- **THEN** plan construction fails with InvalidConfiguration at that node

#### Scenario: Function fails during execution

- **WHEN** an async callback returns an error
- **THEN** the runner supplies the node and one-based step as for other components

### Requirement: Host-selected document stages

The document example SHALL run exactly the selected nonempty prefix of parse, chunk, embed and store. It SHALL preserve the caller's document identity and metadata.

#### Scenario: Stop after chunking

- **WHEN** the host configures parse and chunk for a document with request and tenant metadata
- **THEN** the second node completes with the same identity and metadata and neither embed nor store runs

### Requirement: Ordered bounded scheduling

The runner SHALL default to serial FIFO. A positive concurrency width limited by max_concurrency SHALL allow concurrent branch calls while assigning steps, committing dispatches and returning completions in FIFO order. An ordered batch SHALL apply the width across independent runs with serial branches inside each run.

#### Scenario: Out-of-order completion

- **WHEN** a later sibling completes first
- **THEN** the output order and logical steps follow input order

#### Scenario: Failed group

- **WHEN** multiple component calls fail
- **THEN** admitted calls settle and the earliest logical failure wins without starting a subsequent group

#### Scenario: Cancellation

- **WHEN** cancellation or deadline expiry is observed
- **THEN** no further component is started and the affected run returns no partial output

#### Scenario: Independent messages

- **WHEN** one item of an ordered batch fails
- **THEN** subsequent items remain individually consumable and results are never reordered

### Requirement: Explicit source joins

A join node SHALL declare all distinct incoming sources exactly once and at least two sources. It SHALL accept a single message from each source, presenting the ordered payload array with common metadata to the component once per run. Ordinary nodes SHALL process each incoming message separately.

#### Scenario: Incomplete or conflicting inputs

- **WHEN** a source repeats, metadata differs or only some sources arrive by the end of a run
- **THEN** the run fails with a join diagnostic identifying the target

#### Scenario: Unused branch

- **WHEN** no source reaches a join
- **THEN** it never runs and does not fail the flow
