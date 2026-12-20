# architecture Specification

## Purpose

Define internal pipeline naming and the small public type and error surface used
by the rules crate.
## Requirements
### Requirement: stage entities use module qualification

Internal Rule, Pattern, and Action types SHALL derive their pipeline stage from
the containing module rather than a repeated type prefix.

#### Scenario: compiled pattern signature

- GIVEN code operating on a compiled pattern
- WHEN its internal type is named
- THEN it is written as `compiled::Pattern`
- AND no `CompiledPattern` alias exists

### Requirement: root pipeline names remain concise

The root pipeline containers SHALL remain named `Raw`, `Typed`, `Compiled`, and
`Plan`.

#### Scenario: compiler pipeline

- GIVEN valid JSON Rule IR
- WHEN the internal compilation stages are described
- THEN the pipeline remains `Raw -> Typed -> Compiled -> Plan`

### Requirement: error variants use natural names

In each crate, public `error::Code` variants SHALL use natural Rust condition names and SHALL NOT
repeat `Error` in variant names.

#### Scenario: expression evaluation fails

- GIVEN an expression fails during runtime evaluation
- WHEN its error code is inspected
- THEN the variant is `rules::error::Code::ExpressionEvaluation`
- AND no `ExpressionEvalError` compatibility variant exists

### Requirement: execution behavior is unchanged

The naming change SHALL preserve rule input syntax, matching, policy selection,
action semantics and caching. Only the agreed decision field names and their
serialized size SHALL change in output.

#### Scenario: existing rules execute

- **WHEN** a rule containing an `invoke` action runs within the decision byte limit
- **THEN** the action produces the same command contents and the host retains responsibility for dispatch

### Requirement: domain modes use explicit types

Internal functions SHALL represent mutually exclusive domain modes with enums
instead of boolean arguments whose values require caller-side interpretation.

#### Scenario: quantified matcher call

- GIVEN matcher code selecting `exists` or `not` behavior
- WHEN it calls a quantified matching function
- THEN the mode is represented by an exhaustively matched enum
- AND no boolean argument encodes the quantifier meaning

### Requirement: correlated runtime state has one type owner

Fields that are valid only in correlated combinations SHALL be grouped into an
enum whose variants each represent one valid runtime state.

#### Scenario: Join lookup readiness

- GIVEN an execution-local Join lookup
- WHEN it has no candidates
- THEN it is represented by an explicit empty state
- AND when it is ready, its key shape and buckets coexist in the same state

### Requirement: independent absence remains optional

The implementation SHALL retain `Option` when absence is itself a valid state
independent of neighboring fields.

#### Scenario: lookup optimization unavailable

- GIVEN candidate values that cannot form a semantically safe lookup
- WHEN lookup construction is attempted
- THEN absence selects the existing ordered-scan fallback
- AND that valid fallback is not conflated with an invalid type state

### Requirement: Rust guidelines define type-state modeling

Project Rust guidelines SHALL require invalid states to be made
unrepresentable, while documenting that booleans and `Option` remain valid for
independent binary values and optional data.

#### Scenario: contributor models related fields

- GIVEN a contributor adds fields whose legal values depend on one another
- WHEN the internal Rust type is designed
- THEN the contributor considers an enum or dedicated type
- AND adds exhaustive matching and focused state-transition tests where needed

### Requirement: matcher identity uses an opaque Fact handle

Internal matcher bindings and candidate indexes SHALL store an opaque Fact
handle rather than a raw position in the Fact collection.

#### Scenario: storage position is not a binding contract

- GIVEN a Memory contains interleaved Facts
- WHEN a pattern creates a binding
- THEN the binding stores a Fact handle
- AND no public Decision value exposes the handle representation

### Requirement: Memory resolves handles

Memory SHALL own handle-to-Fact resolution for immutable reads, mutable action
reads, and ordered candidate lookup.

#### Scenario: handle resolves the intended Fact

- GIVEN two Facts have different handles
- WHEN matcher or executor resolves one handle
- THEN it reads or mutates only the associated Fact
- AND it does not infer identity from binding map iteration order

### Requirement: public contracts remain handle-free

FactHandle SHALL remain crate-internal and SHALL NOT change FactRef, Matched,
Decision, JSON Rule IR, or the primary Engine API.

#### Scenario: existing caller executes rules

- GIVEN a caller uses Engine::from_json(rule_json)?.execute(facts)?
- WHEN the handle-based matcher runs
- THEN the caller observes the same public Decision shape
- AND no handle field is serialized

### Requirement: candidate index and state have separate owners

The test-only incremental matcher Index SHALL own only immutable ordered
rule-local Pattern paths, while State SHALL own Facts, handles, candidate evaluation results,
quantified frontiers, and Hits.

#### Scenario: two states use one index

- GIVEN one compiled incremental Index
- WHEN two States insert different Facts
- THEN they share only the immutable Index
- AND their handles, evaluations, and snapshots remain isolated

### Requirement: unsupported shapes are rejected explicitly

Incremental Index compilation SHALL reject malformed empty paths without
invoking the scan matcher as a fallback, while supporting one or more Patterns
using mode one, exists, or not.

#### Scenario: quantified path is compiled

- GIVEN a Rule contains one, exists, and not Patterns
- WHEN incremental Index compilation is attempted
- THEN it succeeds with mode retained in each ordered Pattern stage
- AND no scan fallback is invoked

### Requirement: incremental matcher remains non-production

M9.4.4 SHALL keep the incremental matcher crate-internal and test-only and SHALL
NOT change Engine::execute or add runtime backend selection.

#### Scenario: existing Engine executes

- GIVEN an application calls Engine::execute
- WHEN M9.4.4 is present
- THEN the existing scan matcher remains the production path
- AND no incremental configuration is visible to the caller

### Requirement: ordered rule paths preserve Pattern order

The incremental Index SHALL preserve Rule and Pattern source order in immutable
rule-local paths.

#### Scenario: three Patterns are compiled

- GIVEN a Rule contains three mode-one Patterns
- WHEN its Index is compiled
- THEN propagation stages are ordered Pattern zero, one, and two
- AND terminal metadata remains associated with the source Rule

### Requirement: prefix state is execution-owned

State SHALL own candidate, bound-prefix, and quantified-frontier evaluation
results and SHALL NOT store them in Index or Plan.

#### Scenario: two States share one index

- GIVEN one Index is used by two States
- WHEN different Fact sets are inserted
- THEN prefix results and terminal matches remain isolated
- AND the Index contains no FactHandle or Fact-derived result

### Requirement: quantified state is execution-owned

Quantified frontier cursors, witnesses, failures, and candidate results SHALL
belong to State and SHALL NOT be stored in Index, Plan, Engine, or Plan Cache.

#### Scenario: two States share quantified paths

- GIVEN one Index containing an exists Pattern
- WHEN two States insert different candidate Facts
- THEN each State has independent frontier and witness state
- AND the immutable Index contains no FactHandle or Fact-derived result

### Requirement: quantified candidates remain unbound

An exists or not witness SHALL NOT append its handle to the outgoing bound
prefix or public Hit bindings.

#### Scenario: quantified Pattern precedes another Pattern

- GIVEN an exists order Pattern followed by a product Pattern
- WHEN an order witness permits the product Pattern to match
- THEN the Hit contains the product binding
- AND it does not contain the quantified order binding

### Requirement: execution counters have a single owner

The rules crate SHALL define the public `Stats` type in a dedicated `stats`
module. Result models and runtime contexts MAY contain or update `Stats`, but
they SHALL NOT own its type definition.

#### Scenario: stats are returned with a decision

- **WHEN** a rule execution completes successfully
- **THEN** `Decision.stats` contains a `Stats` value
- **AND** the counters use the concise field names defined by the public
  contract

### Requirement: framework runs remain in memory

The rules and flow crates SHALL NOT own persistence for facts, messages,
workflow checkpoints, events, commands, or business data.

#### Scenario: a host runs a flow

- **WHEN** a component returns a message or a flow fails
- **THEN** the framework returns the value or typed error to the host
- **AND** it does not persist or deliver the value itself

### Requirement: boundary output is deterministic

The framework SHALL preserve caller metadata and deterministic ordering for
rule outputs, route emissions, completions, and execution counters.

#### Scenario: a host retries a run

- **WHEN** the host invokes the same plan with the same input and configuration
- **THEN** the framework produces the same ordered result or the same typed
  error
- **AND** idempotency and retry storage remain host responsibilities

### Requirement: Flow boundary values are transportable

`Message`, `Context`, `Route`, `Completion`, and `Output` SHALL provide stable
Serde representations. Deserializing a `Route` SHALL enforce the same label
invariant as constructing one in Rust.

#### Scenario: a Flow output crosses a process boundary

- **WHEN** a host serializes a completed `Output` and deserializes it later
- **THEN** the output, completions, messages, metadata, and route labels retain
  their values

#### Scenario: an invalid route is received

- **WHEN** a host deserializes a route with an empty or surrounding-whitespace
  label
- **THEN** deserialization fails before the route can enter a run

### Requirement: Flow counters have a single owner

The `flows` crate SHALL define its public `Stats` type in the dedicated
`stats` module. `Output` SHALL contain the value, and `Runner` SHALL update it
without duplicating counter state in the output model.

#### Scenario: a run completes with branches

- **WHEN** a Flow executes component steps, emits routes, and completes
  branches
- **THEN** `Output.stats` reports `steps`, `emits`, and `completions`
- **AND** the values are deterministic and match the returned completions

### Requirement: shared JSON decoding and package isolation

Both packages SHALL use one duplicate-key rejecting JSON parser. Their packaged sources SHALL build outside the checkout without parent source includes.

#### Scenario: escaped duplicate key in a nested object

- **WHEN** a nested object repeats a decoded key in either definition
- **THEN** parsing fails before constructing the plan

### Requirement: Independent consumer checks

The workspace SHALL verify local dependencies, the documented registry release and the packaged candidates independently. The halo-flows package SHALL export flows and depend on the matching workspace version of halo-rules. Registry examples SHALL reference published releases independently of the local candidate versions.

#### Scenario: Registry quick start

- **WHEN** CI exercises the published rules dependency
- **THEN** an independent project runs the README quick start with the documented registry version and no path override

#### Scenario: Packaged quick starts

- **WHEN** both candidates are packaged before upload
- **THEN** independent projects run the packaged README examples using the archives and resolve the Flow dependency to the packaged rules candidate

### Requirement: Independent scan storage

Ordinary execution SHALL reuse its dense input vector and SHALL NOT hold revisions, tombstones or incremental-only configuration. The experimental matcher SHALL keep revision overflow protection, stable handles and rollback with private bounds for evaluations, frontiers and dependencies.

#### Scenario: Independent memory

- **WHEN** the same facts are used for a scan and an incremental replay
- **THEN** the scan preserves input order without allocating revision slots and the replay retains the original mutation limits

### Requirement: Runtime ownership

An execution context SHALL own only the live facts, access to prepared values and a fresh evaluation budget. A separate collector SHALL own staged results and enforce output count and byte budgets. Public naming changes SHALL be reviewed for Rust and JSON impact before adoption.

#### Scenario: An assignment changes the final shape

- **WHEN** an action changes the size of a fact
- **THEN** staged items are charged once, final JSON includes the resulting facts and a failure exposes no partial decision

### Requirement: Minimum toolchain verification

CI SHALL run an independent consumer of both workspace crates with their declared minimum Rust version separately from stable workspace verification.

#### Scenario: Local candidate dependencies

- **WHEN** the minimum-version job runs
- **THEN** it compiles the local libraries, runs the client and verifies the Flow and rule integrations

### Requirement: Concise public types

Each crate SHALL provide its own `error::Code`. Rule inputs SHALL implement
`rules::fact::Input` using `into_facts()`. Assignment and command records SHALL
be `rules::Update` and `rules::Command`. Replaced names SHALL have no aliases.

#### Scenario: Custom input and typed output

- **WHEN** a client executes a custom input, a single Fact or a vector of facts
- **THEN** it can read typed updates and commands and inspect both error domains separately

### Requirement: Public API has one owner per responsibility

The published rules crate SHALL expose rule execution, facts, decision records, errors and observation through intentional modules. The published Flow crate SHALL expose graph construction, component registration, message execution, run controls and output through intentional modules. Implementation helpers SHALL remain private.

#### Scenario: External consumer uses the documented surface

- **WHEN** an independent crate uses a Fact, Engine, Decision, Command, Update, error::Code, fact::Input, Plan, Registry and Runner
- **THEN** it compiles without importing implementation modules
- **AND** internal matcher, compiler and scheduler modules are not required

### Requirement: Result types have one public path

The rules and Flow crates SHALL expose statistics through `rules::Stats` and `flows::Stats`. Their internal `stats` modules SHALL remain private. The schema version module SHALL remain private because it is only used while compiling Rule IR. A public module SHALL have a distinct extension, diagnostic, transport or execution-control responsibility.

#### Scenario: Consumer imports the documented result type

- **WHEN** an independent crate reads `Decision::stats` or `Output::stats`
- **THEN** it can import the type from the crate root
- **AND** it does not need a second public module path for the same type
