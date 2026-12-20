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

### Requirement: Awaitable cooperative cancellation

A token SHALL notify all current waiters and resolve subsequent waits immediately. Dropping a waiter SHALL leave other waiters intact. Components SHALL be able to await the shared token through their invocation context.

#### Scenario: Waiting component

- **WHEN** cancellation fires during an asynchronous wait
- **THEN** the component can finish cooperatively and no later node starts

### Requirement: Context per batch item

An ordered batch SHALL support an immutable business context per message. Each item SHALL see only its own context and yield results in input order with the same controls, independent budgets and errors as an individual serial run.

#### Scenario: Interleaved tenants

- **WHEN** two tenant contexts alternate and a later item finishes first or fails
- **THEN** the stream preserves input order and context isolation, including after failure

### Requirement: Explicit decision output

A decision node SHALL accept a Fact array and select either a full decision by default or the final Fact array through an explicit facts output. Both outputs SHALL preserve metadata and the matched or unmatched route. Invalid selections SHALL fail graph construction.

#### Scenario: Three consecutive decisions

- **WHEN** validation and risk nodes emit facts to a discount node
- **THEN** the final node sees earlier assignments and the original metadata

#### Scenario: Projected decision exceeds a rule budget

- **WHEN** a full decision exceeds its rule output budget but only facts are requested
- **THEN** execution fails before projection and retains the rule cause

#### Scenario: Shared command contract

- **WHEN** a decision node returns its complete decision
- **THEN** its payload has the same commands array and stats.selected count as direct rule execution
- **AND** the facts projection still contains only facts

### Requirement: Host-configured decisions

A registered decision factory SHALL compile each node with its own configured compiler, isolate plans across registries and create an optional rule observer per invocation from the current context. Rule errors SHALL retain their typed causes and flow locations.

#### Scenario: Different implementations of one function

- **WHEN** two registries compile the same rule text with different functions of the same name
- **THEN** each graph executes its own implementation and configured limits

#### Scenario: Concurrent observation

- **WHEN** a reusable node is executed in a batch
- **THEN** each item receives independent observer state for its own context

### Requirement: Structured flow definitions

A plan SHALL accept an owned JSON graph, enforce its compact definition byte limit before invoking factories and use the same graph validation, configuration and error paths as the compact text form.

#### Scenario: Oversized graph

- **WHEN** a structured definition exceeds the limit
- **THEN** no component is built and a resource limit error is returned

### Requirement: Join input diagnostics

A duplicate or metadata mismatch SHALL identify the join target and the input node with its logical step. A partial join SHALL list missing sources in declared order without a fabricated step.

#### Scenario: Bad second input

- **WHEN** a message conflicts with earlier metadata
- **THEN** the error identifies the receiving join and separately the source of the conflicting input

### Requirement: Optional run observation

Flow SHALL support opt-in synchronous observation of actual starts and finishes, successfully dispatched emissions in FIFO order and the final run error. Batch events SHALL identify the input index. Observation SHALL NOT change scheduling or budgets.

#### Scenario: Later branch finishes first

- **WHEN** two admitted components return in reverse order
- **THEN** finishes reflect actual completion and dispatched routes still follow logical step order

### Requirement: Flow explanation

A single explained Flow SHALL record only started invocations, at most max_steps, in logical order. Failure SHALL carry the original error and reached steps without any partial output.

#### Scenario: Admission rejected

- **WHEN** cancellation or a limit prevents a component call
- **THEN** the error is preserved and no invocation is recorded for that component

### Requirement: Decision error provenance

Decision registration, configuration parsing, construction and invocation SHALL be separate responsibilities. Compilation and execution failures SHALL retain their original rules error as a typed cause.

#### Scenario: Build and runtime failures

- **WHEN** a decision rule fails at compile time or invocation time
- **THEN** the Flow error identifies the node, supplies a step only for invocation, and preserves the underlying rule code, path and phase

### Requirement: Business examples preserve host boundaries

Each business example SHALL show framework execution and leave persistence, external I/O, retries, embedding, object storage and message delivery to host code.

#### Scenario: Decision output reaches a host boundary

- **WHEN** an example evaluates a business input
- **THEN** it prints or returns facts, events, commands, routes or metadata that the host can consume
- **AND** the framework does not perform the external side effect
