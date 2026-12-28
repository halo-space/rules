# flow-runtime Specification

## Purpose

Define the serialized message-size boundary for bounded, in-memory Flow runs.
## Requirements
### Requirement: Flow messages have a bounded serialized size

Flow execution SHALL apply `Limits.run.max_message_bytes` to the serialized JSON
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

- **WHEN** a shared async handler node supplies config other than omitted, null or an empty object
- **THEN** plan construction fails with InvalidConfiguration at that node

#### Scenario: Function fails during execution

- **WHEN** an async callback returns an error
- **THEN** the runner supplies the node and one-based step as for other components

#### Scenario: Configured component constructor

- **WHEN** a host registers a constructor taking a JSON configuration reference and returning a concrete component or Flow error
- **THEN** it SHALL use the same factory path, validating each node once during graph construction and retaining the node id on error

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

### Requirement: Flow errors expose a stable host boundary

Flow execution SHALL expose a stable `error::Code`, node and optional step.
Decision components SHALL expose the original `rules::Error` through the
standard `std::error::Error::source()` chain. Ordinary component errors SHALL
not acquire an invented source.

#### Scenario: A decision failure keeps its rule cause

- **WHEN** a decision component fails while compiling or executing rules
- **THEN** the Flow error has the decision error code and `source()` returns the
  original `rules::Error`

#### Scenario: A component failure has no fabricated cause

- **WHEN** a host component returns a Flow error directly
- **THEN** the error keeps its Flow code and `source()` is empty

### Requirement: Control and batch semantics are explicit

`Cancelled` and `DeadlineExceeded` SHALL terminate the current run without
starting later work. `Runner::batch` SHALL yield independent item results in
input order, including per-item control errors, and SHALL stop pulling after
the stream is dropped.

#### Scenario: Cancellation prevents later work

- **WHEN** a shared cancellation is signalled before a pending component starts
- **THEN** that component and its downstream work are not started and the item
  returns `Cancelled`

#### Scenario: Batch item errors remain independent

- **WHEN** one batch item returns a component error
- **THEN** its result contains that error while other accepted items retain
  their own result positions

### Requirement: Flow context roles have distinct public names

The Flow crate SHALL expose root `Vars` for caller-owned business variables and
`flow::Node` for one component invocation's node metadata and controls. The
component trait and registry handlers SHALL use `flow::Node`. No public
`Context` alias SHALL remain.

#### Scenario: A host supplies variables to a run

- **WHEN** the host supplies a variable and message pair to `run`, `run_with`, `explain` or `batch`
- **THEN** it supplies `Vars` and the runner preserves those values per item

#### Scenario: A component reads its invocation

- **WHEN** a component executes
- **THEN** it receives `flow::Node` and can read variables, node id, step and
  cooperative controls from that value

### Requirement: Renaming does not alter runtime behavior

The rename SHALL preserve variable lookup, serialization, batch isolation,
node metadata, cancellation and deadline behavior.

#### Scenario: Two batch items use different variables

- **WHEN** two `(Vars, Message)` inputs execute concurrently
- **THEN** each component observes only its own variables and existing ordering
  and error semantics remain unchanged

### Requirement: Flow limits have phase ownership

Runner::build_with SHALL accept one Flow Limits. Only compile SHALL bound definition bytes, nodes and edges. The plan SHALL retain only run settings for messages, variables, buffers, output bytes, pending work, concurrency, steps and completions. Runner::limits SHALL return that run group. Run options SHALL respect the plan ceiling. Decision nodes SHALL retain their own rules compiler limits.

#### Scenario: Graph fits but a run cannot start

- **WHEN** a graph is within compile limits but the pending limit is zero
- **THEN** compilation succeeds and the initial admission fails before component invocation

### Requirement: Optional Flow diagnostics

Flow SHALL construct observer notifications only when an observer is present. Explained calls SHALL use plan-owned node names and a single step log. Ordinary and observed runs SHALL NOT allocate that history.

#### Scenario: Concurrent observation and explanation

- **WHEN** an observer accompanies an explained run with out-of-order returns
- **THEN** finish notifications retain actual return order, steps retain logical order and each invocation appears once

#### Scenario: Dispatch fails

- **WHEN** a group starts and later fails a staging or dispatch check
- **THEN** the explanation retains all started invocations without any partial output

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL reserve the initial message using its pending slot, depth, message size and buffer bytes, then validate each supplied variable before checking cancellation, the deadline or the step limit. Runner::check SHALL accept `&Message`, `&run::Input`, `&(Vars, Message)` and `(&Vars, &Message)` through `run::View`. It SHALL validate synchronously without cloning, consuming or retaining the input. Runner::check_batch SHALL perform the same check on each borrowed or owned item only when requested, without copying borrowed JSON or retaining individual items after validation.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once

#### Scenario: Invalid message and variables

- **WHEN** both a message and a variable violate admission limits
- **THEN** preflight and execution report the message admission error first

#### Scenario: Reuse after a borrowed check

- **WHEN** a host checks a complete input successfully or receives an error
- **THEN** both the original variables and message remain available to inspect or move
- **AND** a later run validates the values it actually receives without relying on prior preflight

#### Scenario: Identical admission priorities

- **WHEN** the same input violates several limits
- **THEN** single and batch preflight return identical errors with the entry node and step one
- **AND** pending capacity, payload depth, metadata depth, message bytes, buffer bytes, variable depths and variable bytes take precedence in that order
- **AND** neither preflight starts a component or processes control options

#### Scenario: Borrowing unchecked input

- **WHEN** a host checks an input containing a variable with 20,000 nested arrays
- **THEN** admission rejects the variable depth without copying the tree and the host can safely drop the original Vars

#### Scenario: Batch preflight borrows unchecked input

- **WHEN** a borrowed message, metadata value or variable contains 20,000 nested containers
- **THEN** the same first limit, entry node and step as single preflight are reported
- **AND** the owner can inspect or safely drop the original and later items remain checkable

### Requirement: Flow message depth

Flow SHALL check the payload and each metadata value independently before
measuring serialized bytes. Each array and object counts as one level, even
when empty. Scalars count as zero. The Message envelope and metadata key map
do not count. The ceiling SHALL be 127. The first excessive container SHALL
produce ResourceLimitExceeded at 128 for message depth or metadata depth.
The same check SHALL apply to preflight, execution, concurrent staging,
completion, routing before fan-out and the assembled join.

#### Scenario: Entry rejected

- **WHEN** the payload or a metadata value has 128 nested containers
- **THEN** preflight and execution report the entry node and step one without invoking a component

#### Scenario: Deep emission

- **WHEN** a component emits an over-depth message to multiple targets
- **THEN** the limit failure identifies the producer and step before any fan-out clone

#### Scenario: Join adds a container

- **WHEN** a join combines inputs with a deepest payload of 127 levels
- **THEN** its new array fails at the receiving node with the triggering input and step
- **AND** combining payloads of 126 levels with equal metadata values of 127 levels passes the depth check

### Requirement: Safe disposal of unchecked messages

Message SHALL preserve values until ownership is transferred or the message
is dropped. Dropping it SHALL bound call stack use independently of untrusted
depth, including messages never measured. Borrowed checks SHALL leave the
original message intact. Extraction SHALL transfer both raw parts to the host.

#### Scenario: Earlier failure or cancellation

- **WHEN** a route error or cancellation discards an outcome containing very deep messages
- **THEN** the earlier error is preserved and all remaining messages are safely released

#### Scenario: Abandoned work

- **WHEN** a future or batch owning deep messages is dropped before processing all inputs
- **THEN** those messages are safely released without forcing further input or component calls

### Requirement: Resolve all node factories before construction

For text and owned JSON definitions, the compiler SHALL validate graph
structure, compile limits and joins before resolving component kinds.
It SHALL resolve all node registrations before invoking any factory.

#### Scenario: More than one kind is missing

- **WHEN** a valid graph references unregistered kinds after a registered node
- **THEN** compilation SHALL return `UnknownComponent` at the first missing node in declaration order, without a step or any factory call, even if an earlier factory or route would fail

#### Scenario: Invalid graph also references a missing kind

- **WHEN** a graph or limit check fails and a node kind is unregistered
- **THEN** the graph or limit error SHALL take precedence and no factory SHALL run

#### Scenario: Multiple nodes use the same kind

- **WHEN** all kinds resolve and all nodes are valid
- **THEN** the compiler SHALL invoke the corresponding factory once per node with its own configuration in node declaration order, independent of entry and edge order
- **AND** the runner SHALL reuse those components without consulting the registry

#### Scenario: Configuration or component routes are invalid

- **WHEN** all kinds resolve but a factory or its declared route validation fails
- **THEN** compilation SHALL preserve the error at that node and SHALL NOT invoke factories for later nodes

### Requirement: Bounded Flow variables

Flow SHALL check each Vars value independently with the same depth ceiling
as message payloads. Arrays and objects, including empty ones, SHALL each
add one level. Scalars, the variables map and the Vars envelope SHALL add
none. Variable values SHALL NOT be charged against message or buffer bytes.

#### Scenario: Variables at the ceiling

- **WHEN** a message fits its own limits and two variables each have 127 nested containers
- **THEN** admission succeeds and the component sees both original values

#### Scenario: Variable too deep

- **WHEN** a variable contains a 128th nested container
- **THEN** batch preflight and execution return ResourceLimitExceeded for variable depth at the entry node and step one
- **AND** no component starts, explanation records no steps and an execution observer receives one terminal error with the original item index when applicable
- **AND** later valid items can run independently

### Requirement: Safe disposal of unchecked variables

Vars SHALL preserve the supplied values and their serialized form. Dropping
Vars SHALL bound call stack use regardless of JSON depth, even when a prior
error, cancellation or early exit bypasses validation.

#### Scenario: Unpolled input

- **WHEN** a caller drops an unpolled run or an unread batch holding Vars with 20,000 nested containers
- **THEN** cleanup completes without polling the input or recursively dropping the deep tree

### Requirement: Flow variable byte admission

Flow SHALL check the complete map byte budget after message reservation
and all variable depth checks and before cancellation, deadline, step checks
or callbacks. Execution and lazy batch preflight SHALL use the same check.
A batch SHALL admit each pulled input before pulling the next, retaining
only an error for a rejected slot. Accepted inputs and rejection results
SHALL respect the existing ordered window and item isolation.

#### Scenario: Oversized variable map

- **WHEN** the compact map is one byte over the limit
- **THEN** admission returns ResourceLimitExceeded for `variable bytes` at the entry node and step one without exposing variable keys or values
- **AND** no component starts, explanation has no steps and an execution observer receives one error with the applicable item index

#### Scenario: Competing input errors

- **WHEN** a map exceeds both depth and byte limits
- **THEN** variable depth wins, subject to earlier width and message errors

#### Scenario: Lazy batch with invalid inputs

- **WHEN** a requested window includes oversized maps followed by valid inputs
- **THEN** the runner drops each rejected input before requesting another, yields results in input order and runs valid items independently
- **AND** preflight pulls only one item per request and starts no components

### Requirement: Decision Fact input shape

A decision SHALL decode the current message payload as an array of named
Fact objects in input order before invoking the rule engine or constructing
a rule observer. Each object SHALL contain string `type` and `id` fields and
a `data` value. These required fields SHALL be checked in that order before
unexpected fields, which SHALL be diagnosed in lexical order. Data object
validation and identity checks SHALL remain rule engine responsibilities.

#### Scenario: Non-array input or malformed element

- **WHEN** the payload is not an array or one element is not an object, including a positional array
- **THEN** the node returns InvalidMessage at `payload` or the zero-based `payload[i]` respectively
- **AND** no rule cause or result route is produced

#### Scenario: Missing or ill-typed field

- **WHEN** the second Fact lacks `id` or supplies a non-string `id`
- **THEN** the node reports InvalidMessage at `payload[1].id` before starting any rule work
- **AND** a later valid batch item can still succeed

#### Scenario: Unexpected keys

- **WHEN** the second Fact has an extra key named `bad.key`
- **THEN** the error path is `payload[1]["bad.key"]` with the key represented as a single JSON string

#### Scenario: Valid inputs

- **WHEN** a payload is an empty array or contains valid facts with arbitrary object data
- **THEN** the usual decision, route and message metadata are preserved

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

### Requirement: Flow definitions require named records

The runner SHALL require a JSON object for the graph and each node and edge before graph validation and component creation. It SHALL leave the schema of each config to its component.

#### Scenario: Positional graph record

- **WHEN** a graph, node or edge is supplied as an array via text or a structured value
- **THEN** both build paths fail with `InvalidJson` at `$`, `nodes[i]` or `edges[i]` without inferring a node ID or execution step
- **AND** no component factory runs and the error snapshot preserves the path

#### Scenario: Embedded rule record

- **WHEN** a decision component receives a positional record inside its rule definition
- **THEN** Flow reports `InvalidConfiguration` under the node's `config.rules` with the node ID and no step
- **AND** the serialized cause retains the relative rule path, compile phase and original rule code

#### Scenario: Valid arrays in a graph

- **WHEN** a component accepts an array config or the graph includes valid join or unhandled lists
- **THEN** the graph record checks preserve those lists and pass config through to the factory

### Requirement: Parallel staging accounts for whole replies

The runner SHALL settle admitted calls before returning a group staging
failure. It SHALL count each wholly valid reply once, including all messages
in an emission, independently of completion order. A rejected message SHALL
exclude the entire reply. A confirmed group overflow SHALL prevent dispatch
and take precedence at the group's first node and step with the configured
maximum and the full valid total, capped at the largest representable count.

#### Scenario: A later message invalidates a large emission

- **WHEN** a valid prefix exceeds the group allowance but a later message in that reply violates a message limit
- **THEN** the prefix contributes no staged bytes and the original individual error participates in normal logical order

#### Scenario: A confirmed failure still drains the group

- **WHEN** valid replies exceed the group allowance and further peers complete or fail
- **THEN** remaining valid replies contribute to the exact diagnostic and invalid replies contribute nothing
- **AND** no result is dispatched and unchecked payloads and metadata are released safely

#### Scenario: Exact fit

- **WHEN** the staged bytes equal the maximum
- **THEN** dispatch proceeds in logical order under the independent retained budget

### Requirement: Flow output has an independent compact byte limit

Flow SHALL apply `limits::Run::max_output_bytes` independently to every run
or batch item, defaulting to 32 MiB. The limit SHALL include the complete
compact UTF-8 JSON representation of Output, including escaped names,
optional routes, messages, separators, graph ID and final statistics.
Message admission, retained bytes and parallel staging SHALL keep their
existing accounting. Preflight SHALL NOT attempt to predict output size.

#### Scenario: Repeated terminal labels

- **WHEN** a complete or unhandled record would put the accumulated records and separators over the output limit
- **THEN** reject it before copying its node label or appending the completion
- **AND** report ResourceLimitExceeded for output bytes at the dispatch node and step after the usual count, message and buffer checks
- **AND** reuse measured message bytes without serializing message content again

#### Scenario: The outer envelope exceeds the remaining allowance

- **WHEN** the completion sequence fits and there are no incomplete joins
- **THEN** include the actual graph ID, counters and remaining framing exactly once
- **AND** accept equality and reject an excess at the output root without a partial result

#### Scenario: A failed item is followed by a smaller one

- **WHEN** a batch item reaches the output limit and the next item fits
- **THEN** only the offending item fails and the original error reaches its observer once
- **AND** the next item receives the full independent limit

### Requirement: Decision input follows the rules record contract

A decision node SHALL use the same named Fact record contract as direct
decoding, preserving payload paths, failure order and the cause boundary.

#### Scenario: A later malformed record

- **WHEN** a previous record has a semantic issue but a later entry is positional
- **THEN** the message fails at that entry with InvalidMessage before rule execution and without a rule cause

#### Scenario: Named record reaches admission

- **WHEN** all required fields exist and data is an array
- **THEN** the node reports ComponentExecution at the payload data field
- **AND** its source remains the original InvalidFact at the corresponding facts data field

### Requirement: Preflight explicit Flow exits before factory resolution

For both text and structured definitions, the compiler SHALL check all
unhandled labels after graph structure and join validation and before looking
up component kinds. In either strict mode it SHALL reject empty or untrimmed
labels, duplicates within a node and labels used by that node's outgoing
edges. The first invalid label in node declaration and list order SHALL
produce InvalidDefinition with the node ID, nodes[i].unhandled[j] path and
no step. No factory SHALL be invoked for these errors.

#### Scenario: Invalid exit on a later node

- **WHEN** an earlier node has a missing registration or invalid configuration and a later node repeats an exit
- **THEN** report the second occurrence at the later node without calling any factory

#### Scenario: Earlier graph error

- **WHEN** a graph has both an invalid join and a conflicting exit
- **THEN** the join error wins and no factory runs

#### Scenario: Node-local labels

- **WHEN** a label is connected to multiple targets at its source and listed as unhandled at one of those targets
- **THEN** the incoming edges do not prevent the target from declaring that exit
- **AND** declaring the same exit at the source fails at its original list index

#### Scenario: Checks requiring a component

- **WHEN** the explicit exits pass structural validation and all kinds resolve
- **THEN** each built component is checked for duplicate declarations, unsupported edges, unknown explicit exits and missing strict coverage in that order
- **AND** unknown exits use input order and missing strict coverage uses component order
- **AND** any such failure prevents later factories from running

### Requirement: Wake suspended invocations

Flow SHALL enforce an absolute deadline and explicit cancellation when
a component suspends, even without a component wake. Each started invocation
SHALL release its future and waits on return, interruption or abandonment.
An expired deadline SHALL NOT signal the cancellation token.

#### Scenario: A component never wakes

- **WHEN** an executor polls a run to Pending and the deadline elapses
- **THEN** the executor is woken and the suspended call fails with DeadlineExceeded at its node and step without polling the component again
- **AND** a run with no deadline still wakes on explicit cancellation and fails with Cancelled if the component remains pending

#### Scenario: Both controls and ready results

- **WHEN** both controls are observed at the same check
- **THEN** Cancelled wins, while admission errors still precede controls
- **AND** a ready component error keeps its priority over the subsequent commit check

#### Scenario: Concurrent calls and reporting

- **WHEN** an admitted group contains a pending call at expiry
- **THEN** interrupted invocations finish with their control errors, existing staging and logical error priorities apply and no subsequent node starts
- **AND** the observer receives one final run error and explanation contains only started calls

#### Scenario: An earlier branch has already succeeded

- **WHEN** a later sibling stalls until deadline and no explicit cancellation wins
- **THEN** after the group staging check the earliest failed reply in logical order supplies the error location, without blaming the completed branch for a blocked dispatch

#### Scenario: Ordered batch

- **WHEN** a shared absolute deadline elapses while a batch has pending items
- **THEN** settled results keep their positions, pending and later admitted items check the same deadline and the stream remains lazy
- **AND** dropping a stream releases in-flight calls without cancelling the shared token

### Requirement: Inspect a Flow without constructing components

The runtime SHALL support static inspection of text and structured definitions with default or explicit compile limits. Inspection SHALL share JSON admission, schema, topology, join and explicit exit validation with runner construction. It SHALL NOT invoke a factory, a user handler, an embedded rule compiler or a host function.

#### Scenario: Edit without a registry

- **WHEN** a valid graph is inspected without a registry
- **THEN** each node is marked unchecked and declared edges, joins and explicit exits remain visible
- **AND** structural errors, input limits and their locations match construction

#### Scenario: Resolve all registrations first

- **WHEN** a registry is supplied
- **THEN** structural errors precede registration errors and every kind is resolved before checking any bound node
- **AND** a missing kind reports the same node and field as construction

#### Scenario: Verify a fixed handler and defer a factory

- **WHEN** all kinds resolve
- **THEN** inspection checks bound handlers in node order with construction's configuration, route and strict coverage rules
- **AND** a factory is marked deferred even when registered as a decision component
- **AND** normal construction retains its original interleaved factory and route error order

### Requirement: Ordered Flow preview

Inspection SHALL return a serializable graph containing its identity, entry, strictness, nodes and edges in source order. Each node SHALL expose its identity, kind, join order, explicit exits and verification status. The preview SHALL omit configuration and execution data.

#### Scenario: Distinguish known exits from unknown declarations

- **WHEN** a checked handler has connected and untargeted routes
- **THEN** its declared routes and all untargeted routes are shown in handler order, including implicit exits
- **AND** a checked terminal has empty declarations while unchecked and deferred nodes have no inferred declarations
- **AND** fan-out edges and join sources retain their respective declared order

### Requirement: Shared fixed route declarations

A graph build or registered preview SHALL reuse a bound handler's route lookup across its nodes. A plan SHALL keep wiring specific to each node and SHALL NOT require the registry during execution.

#### Scenario: A shared declaration has different connections

- **WHEN** multiple nodes use the same fixed handler and have different outgoing edges
- **THEN** each node dispatches only its own targets in edge order and a declared but unwired label remains an unhandled exit
- **AND** previews retain handler order for declarations and exits, while undeclared emissions still fail at the emitting node and step

#### Scenario: Shared storage does not change diagnostic precedence

- **WHEN** a bound handler has invalid configuration, duplicate declarations, invalid wiring or missing strict coverage
- **THEN** preview and construction retain the first applicable diagnostic in the original order with its source node and field
- **AND** duplicate labels remain a graph-time error and explicit unhandled errors precede the first missing route in declaration order

#### Scenario: Factory routes are not fixed by kind

- **WHEN** a factory is used by multiple nodes
- **THEN** construction validates each component's own routes before calling the next factory in declaration order
- **AND** inspection defers the factory without calling it
