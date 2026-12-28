# resource-limits Specification

## Purpose

Define configurable compilation and execution boundaries that fail explicitly
without truncating successful rule decision or changing Plan semantics.
## Requirements
### Requirement: engine construction has finite default limits

Engine::build and both compilation paths on Compiler::new() SHALL use the same finite compilation and execution limits.

#### Scenario: Default construction

- **WHEN** a valid rule within default limits is compiled directly or using a caller-owned cache
- **THEN** execution uses default limits without additional configuration

### Requirement: callers can select explicit limits

The rules crate SHALL accept a single Limits through Compiler::with_limits with independent compile and run groups. Both groups SHALL retain finite defaults and max_* names without flat aliases. The complete compile group SHALL participate in plan cache identity. Engine::limits SHALL return only the run group.

#### Scenario: small execution budget

- **WHEN** a host reduces the run binding limit on a cache hit
- **THEN** the engine uses that limit without changing plan identity

#### Scenario: strict compilation after a permissive build

- **WHEN** a host changes a compile limit and reuses a cache
- **THEN** the previous plan cannot bypass the new limit

### Requirement: expression compilation is bounded

The compiler SHALL reject an expression before accepting its AST when source
bytes, tokens, parser nesting, AST nodes, or AST depth exceed the configured
maximum. The effective maximum for syntax nesting and AST depth SHALL be
the lower of `compile.max_expression_depth` and 127. A smaller configured
limit, including zero, SHALL remain effective. The default SHALL remain 64.
Expression parsing SHALL use explicit frames so host call stack use does
not grow with input nesting. A group, array, call or unary operator SHALL
add one nesting level. Binary operators SHALL contribute to tree depth
without consuming syntactic nesting. Groups SHALL NOT add AST nodes.
Parser changes SHALL preserve precedence, left associativity, function
validation and existing error locations.

#### Scenario: deeply grouped expression

- GIVEN an expression whose grouping exceeds the configured depth
- WHEN Rule JSON is compiled
- THEN construction fails with `ResourceLimitExceeded`
- AND the process does not recurse beyond the configured parser boundary

#### Scenario: long binary expression

- GIVEN a left-associative expression whose AST exceeds the configured node or
  depth maximum
- WHEN Rule JSON is compiled
- THEN construction fails with `ResourceLimitExceeded`

#### Scenario: expression inside an action template

- GIVEN an event or invoke template expression that exceeds a compilation limit
- WHEN Rule JSON is compiled
- THEN the same expression limits are enforced as for Pattern conditions

#### Scenario: A relaxed parser budget

- **WHEN** a host sets the depth to 1,202 and a condition wraps `true` in 1,200 pairs of parentheses
- **THEN** validation, direct compilation and cached compilation SHALL return `ResourceLimitExceeded` for `expression parser nesting` at the original field, with maximum 127 and attempted 128
- **AND** the failed definition SHALL NOT enter the cache

#### Scenario: Deep expressions without grouping

- **WHEN** a binary chain builds a tree of depth 128 with no parentheses under a depth setting above 127
- **THEN** compilation SHALL fail with `expression AST depth` at the original field

#### Scenario: Independent boundaries

- **WHEN** the configured depth is at least 127
- **THEN** 127 redundant groups around a single literal SHALL pass the nesting check
- **AND** 127 unary operators enclosing a literal SHALL pass nesting but fail tree depth
- **AND** calls and arrays SHALL count sibling items independently at the same depth

### Requirement: partial binding materialization is bounded

The matcher SHALL reject matching when the successful partial bindings after a
Pattern would exceed `max_bindings`.

#### Scenario: broad two-pattern rule

- GIVEN two unconstrained Patterns whose candidates form a Cartesian product
- WHEN the product exceeds `max_bindings`
- THEN execution fails with `ResourceLimitExceeded`
- AND no partial Decision is returned

#### Scenario: checked Cartesian growth

- GIVEN binding and candidate counts whose multiplication cannot be represented
  as `usize`
- WHEN expansion capacity is calculated
- THEN execution returns `ResourceLimitExceeded` instead of wrapping

### Requirement: aggregate hit materialization is bounded

The matcher SHALL reject execution when aggregate hits across rules would
exceed `max_hits` before hit policy is applied.

#### Scenario: first policy still exceeds matching budget

- GIVEN hit policy `first` and rules producing more hits than permitted
- WHEN execution matches the rules
- THEN execution fails with `ResourceLimitExceeded`
- AND hit policy does not hide the excess work

### Requirement: cache reuse respects compilation limits

Plan Cache identity SHALL include all compilation limits and SHALL exclude
execution-only limits.

#### Scenario: strict request follows permissive cached compilation

- GIVEN one Rule JSON Plan cached under permissive compilation limits
- WHEN the same JSON is requested with stricter compilation limits that it
  exceeds
- THEN the permissive cache entry is not reused
- AND strict construction fails with `ResourceLimitExceeded`

#### Scenario: execution limits differ

- GIVEN the same Rule JSON and compilation limits
- WHEN two Engines use different execution limits with one Plan Cache
- THEN both Engines may reuse one cached Plan
- AND each Engine applies its own execution limits

### Requirement: resource failures are explicit and deterministic

Every configured or allocation resource failure SHALL return
`error::Code::ResourceLimitExceeded`, SHALL identify the active rule when known,
and SHALL NOT be converted to a no-match or truncated successful result.

#### Scenario: conditional match exceeds binding limit

- GIVEN candidate conditions that produce one binding beyond the configured
  maximum
- WHEN the additional binding is encountered
- THEN matching stops at that deterministic boundary
- AND the error identifies the active rule

### Requirement: execution fact count is bounded

The Engine SHALL reject an execution before building Memory when the caller
provides more Facts than `max_facts`.

#### Scenario: oversized fact input

- GIVEN an Engine with an explicit fact limit
- AND an input containing one Fact beyond that limit
- WHEN `Engine::execute` is called
- THEN execution fails with `ResourceLimitExceeded`
- AND no Memory index or partial Decision is built

### Requirement: aggregate matcher candidate visits are bounded

The matcher SHALL bound candidate visits across all rules in one execution,
including condition inspection and execution-local Join lookup construction.

#### Scenario: fallback Join exceeds candidate visits

- GIVEN a Join whose key type requires ordered fallback scanning
- AND matching would inspect more candidates than `max_visits`
- WHEN the Engine executes
- THEN execution fails with `ResourceLimitExceeded`
- AND the error identifies the active rule

### Requirement: new execution limits do not change Plan Cache identity

Fact and candidate-visit limits SHALL be held by each Engine and SHALL NOT
participate in Plan Cache identity.

#### Scenario: Engines use different candidate budgets

- GIVEN the same Rule JSON and compilation limits
- WHEN two Engines use different candidate-visit limits with one Plan Cache
- THEN both Engines reuse one Plan
- AND each execution applies its own candidate-visit limit

### Requirement: prefix boundaries use existing limits

The scanner SHALL enforce max_bindings after each successful Pattern prefix and max_hits after each completed Rule before policy selection.

#### Scenario: Intermediate prefix exceeds binding limit

- **WHEN** the first Pattern creates too many bindings
- **THEN** execution returns ResourceLimitExceeded before evaluating later Patterns

### Requirement: quantified candidate accounting short-circuits

Canonical candidate-visit accounting SHALL stop at the first quantified witness
or strict error and SHALL NOT charge suppressed later candidates.

#### Scenario: exists witness precedes an error candidate

- GIVEN an exists Pattern whose first candidate matches
- AND a later candidate would error
- WHEN the engine runs with a tight visit budget
- THEN only work through the witness consumes candidate visits
- AND the later candidate neither consumes budget nor reports its error

### Requirement: quantified paths use existing binding limits

Exists and not SHALL retain or remove incoming prefixes without multiplying
them, and every retained prefix SHALL remain subject to max_bindings.

#### Scenario: many incoming prefixes pass exists

- GIVEN an Alpha-only exists witness applies to multiple incoming prefixes
- WHEN the prefixes are retained
- THEN their order and count remain unchanged
- AND no prefix beyond max_bindings is materialized

### Requirement: runtime counters reject representational overflow

Runtime counters SHALL use checked increments and SHALL return
`error::Code::ResourceLimitExceeded` when the next counter value cannot be
represented as a `usize`.

#### Scenario: output counter reaches the representable boundary

- **WHEN** an event, update, or command counter would advance beyond
  `usize::MAX`
- **THEN** execution returns `ResourceLimitExceeded`
- **AND** the corresponding output vector is not extended by the failed item

#### Scenario: action counter reaches the representable boundary

- **WHEN** the selected-hit or action counter would advance beyond
  `usize::MAX`
- **THEN** execution returns `ResourceLimitExceeded`
- **AND** the counter does not wrap

### Requirement: staged results respect the decision budget

The engine SHALL check cumulative append-only result bytes before storing each item and check the final compact JSON including facts and stats without allocating a full encoding.

#### Scenario: repeated events exceed the output budget

- **WHEN** staged events exceed max_decision_bytes
- **THEN** execution stops before later actions and returns ResourceLimitExceeded without a partial Decision

### Requirement: bounded prepared payloads

The compiler SHALL limit the sum of compact JSON value bytes for prepared payloads using max_payload_bytes. The limit SHALL be part of the plan cache key.

#### Scenario: cached plan exceeds a stricter payload limit

- **WHEN** a caller requests a previously compiled plan with a smaller byte budget
- **THEN** the compiler rejects the first excess declaration before caching the result

### Requirement: bounded payload expansion

The compiler SHALL apply max_payload_bytes to intermediate expression arrays while constructing them. Computed payloads SHALL respect max_expression_depth across declarations, counting nested JSON containers in the result.

#### Scenario: expansion through earlier declarations

- **WHEN** a new expression wraps a previous array beyond the configured depth or exceeds the byte limit before a reduction
- **THEN** construction fails at that expression with a resource error

### Requirement: Custom function limits

Each group SHALL independently configure max_calls, max_call_bytes and max_args_bytes. The engine SHALL check argument bytes and call count before custom dispatch, and cumulative result bytes after dispatch. Function result depth SHALL be bounded before serialization by compile.max_expression_depth during static preparation and run.max_value_depth during execution. All scopes in one phase SHALL share counters, with fresh counters for each execution.

#### Scenario: Matching exhausts the budget

- **WHEN** the last allowed call is made during matching and an action needs another call
- **THEN** the action fails with ResourceLimitExceeded before the callback runs

#### Scenario: Payload and run limits

- **WHEN** a static callback fits the compile budget and run allows no callbacks
- **THEN** preparation succeeds and execution rejects the first runtime callback

#### Scenario: Excess result

- **WHEN** the next custom result exceeds the phase's byte or depth bound
- **THEN** evaluation stops before the result can be used

### Requirement: Bounded Flow admission and staging

Pending work, waiting join parts and completions SHALL share the existing retained message budget. Each active join part SHALL occupy a pending slot. The assembled message SHALL pass normal message limits. A parallel group SHALL retain at most max_buffer_bytes of additional staged messages and SHALL NOT start a step beyond max_steps.

#### Scenario: Join exceeds the message limit

- **WHEN** valid input messages would create an oversized aggregate message
- **THEN** the join component is not called and the run fails with a resource limit error

#### Scenario: Excess width

- **WHEN** requested concurrency exceeds the plan limit
- **THEN** execution fails before any component runs

### Requirement: Bounded rule inputs and intermediates

The engine SHALL limit aggregate compact input array bytes including fact identities before matching, bound runtime value bytes and container depth, and limit collected argument bytes before invoking functions. Short-circuited expressions SHALL consume no evaluation budget.

#### Scenario: Large combined input

- **WHEN** individual facts fit but the array exceeds its limit
- **THEN** matching and actions do not start

#### Scenario: Repeated variable expansion

- **WHEN** a variable constructs a value larger or deeper than its limit
- **THEN** execution fails even if the final decision would be small

#### Scenario: Oversized call arguments

- **WHEN** the compact argument array exceeds its limit
- **THEN** the callback is not invoked

### Requirement: Incremental template budget

Rendering SHALL enforce remaining output bytes while building strings and containers, including JSON escapes and UTF-8, without double charging the resulting action.

#### Scenario: Interpolation exceeds remaining space

- **WHEN** a prefix exceeds the remaining decision budget
- **THEN** later template expressions are not evaluated and no partial decision is returned

### Requirement: Phase-local evaluation accounting

All expression scopes SHALL borrow a budget with the phase's value bounds and cumulative call accounting. Compilation and each execution SHALL own independent counters. Arrays, function arguments and callback results SHALL use the same checks in both phases while retaining their own limits.

#### Scenario: Lazy evaluation across repeated runs

- **WHEN** a prepared value and a runtime variable each need the entire call budget in their own phase
- **THEN** repeated reads in one scope and skipped branches do not call the host again and the next execution starts with a fresh budget

### Requirement: Deterministic input checks are available before execution

The rules Engine SHALL expose a check that validates Fact shape, identity,
count, per-Fact bytes and aggregate input bytes using its effective limits. The
Flow Runner SHALL expose a check that validates the initial Message bytes and
one pending admission using its effective limits.

#### Scenario: Invalid input is rejected before work starts

- **WHEN** a Fact or initial Message necessarily exceeds an entry limit
- **THEN** the check returns the same resource or input error as execution
- **AND** no matcher, component, observer start, or action is invoked

### Requirement: Preflight does not predict dynamic budgets

The checks SHALL NOT claim to validate candidate visits, bindings, fan-out,
joins, component calls, actions, completions or final output size. Those limits
remain enforced during execution.

#### Scenario: Dynamic output depends on execution

- **WHEN** an input passes preflight but a component emits too many branches
- **THEN** execution enforces the dynamic limit and preflight remains successful

### Requirement: Rule text satisfies both byte limits

The compiler SHALL check the source length before parsing and charge compact
JSON against the same rule byte limit before consulting the cache or
evaluating static payloads. Owned definitions SHALL use the compact limit.

#### Scenario: A short numeric token expands

- **WHEN** the raw document fits but its decoded compact encoding exceeds the budget
- **THEN** validation, direct compilation and cached compilation all fail at the rule byte limit

### Requirement: Flow admission covers the initial buffer

Runner checks and execution SHALL use the same pending count, message size
and buffer reservation for a single entry message.

#### Scenario: Buffer smaller than the initial message

- **WHEN** the individual message fits but the buffer cannot hold its compact bytes
- **THEN** preflight and execution reject the same entry node at step one before calling any component

### Requirement: Rule input depth is independent of expression evaluation

Rule admission SHALL bound each Fact data object to 127 nested JSON containers
before recursively encoding it. Check and execution SHALL use the same
admission logic. A smaller expression depth budget SHALL apply only on use.

#### Scenario: An input contains excessive nesting

- **WHEN** the data of a fact contains a 128th nested object or array
- **THEN** admission reports ResourceLimitExceeded with limit name `fact depth` and the indexed data path before any execution callback
- **AND** all owned facts are safely released even when another error is reported first

#### Scenario: A later item is valid

- **WHEN** a batch contains a rejected item and then a valid item
- **THEN** the next requested item is checked or run independently

### Requirement: Rule values preserve safe JSON depth across writes and calls

The engine SHALL enforce at most 127 nested containers for expression values
and host function results even when configured limits are higher. Smaller
configured phase limits SHALL take precedence. Assignments SHALL preserve the
fact data ceiling, accounting for enclosing objects and arrays at the target.

#### Scenario: A host returns an excessively deep result

- **WHEN** a static or runtime callback returns an over-depth value
- **THEN** the engine safely disposes of it and reports the `function result depth` limit with source context

#### Scenario: A write would exceed the structural ceiling

- **WHEN** the resolved target depth plus the assigned value depth exceeds 127
- **THEN** the engine rejects the action with the `fact depth` limit before modifying the fact or notifying a successful action
- **AND** the same assignment at exactly 127 containers succeeds

### Requirement: Flow variable byte budget

Flow `limits::Run.max_vars_bytes` SHALL default to 1,048,576 bytes per input.
An empty Vars map SHALL cost zero. A nonempty map SHALL cost its compact JSON
UTF-8 bytes, including escaped keys, delimiters and values, excluding the
outer `variables` field and envelope. Measurement SHALL use checked arithmetic,
stop on excess and avoid materializing the complete encoding. The runtime
SHALL charge the map once per admission, independently of message, staging
and buffer budgets. Hosts remain responsible for pre-construction limits,
allocation overhead, concurrency across runs and total process memory.

#### Scenario: Exact fit on a branching run

- **WHEN** the encoded map fits exactly and the message also fits its own limits
- **THEN** nodes on every branch can borrow the same variables without further byte charges

#### Scenario: No variables allowed

- **WHEN** the limit is zero
- **THEN** a message alone or with an empty map passes the variable check
- **AND** even one key with a null value exceeds the limit

### Requirement: Rendered action data has a structural ceiling

The engine SHALL bound each rendered event payload and command argument object to 127 JSON containers along any path. The root object and every nested array or object count once. Scalars, including interpolated strings, and the surrounding decision records SHALL add no depth to that object.

#### Scenario: A whole expression fits exactly

- **WHEN** the root object and 62 nested containers enclose a permitted 64-container expression result
- **THEN** the 127-container object is accepted if the other budgets permit it
- **AND** the expression value budget applies only to the expression result

#### Scenario: A whole expression exceeds the structural ceiling

- **WHEN** an evaluated value fits its own limits but would create a 128th container in the rendered object
- **THEN** rendering fails before charging that value's output bytes or evaluating later fields or actions
- **AND** the error reports ResourceLimitExceeded, the template depth limit, the rule ID and the template insertion path
- **AND** a Flow decision node retains the rule error as its source

#### Scenario: An earlier limit fails

- **WHEN** the action quota is exhausted or the expression itself violates a limit
- **THEN** that earlier error retains its existing precedence and diagnostics
- **AND** later executions receive fresh budgets

### Requirement: Borrowed admission preserves validation priority and ownership

Borrowed preflight SHALL reuse the owned slice validator with identical first
errors, paths and limit locations. It SHALL leave the original values and their
destruction to the owner, even on rejection. Rejected owned inputs SHALL still
be released safely, including unchecked siblings.

#### Scenario: Multiple faults compete

- **WHEN** a group contains both an invalid identity and a value over budget
- **THEN** count is checked first, identities and shapes precede byte accounting, and borrowed and owned checks agree with execution

#### Scenario: A borrowed input exceeds depth

- **WHEN** a borrowed data object exceeds the structural depth ceiling
- **THEN** preflight reports the indexed data path and fact depth limit without cloning or dropping the object
- **AND** a later owned rejection safely releases the same input

### Requirement: Definition byte checks preserve boundary diagnostics

Text admission SHALL enforce the caller's raw byte limit before cache access,
static evaluation or graph factories. The public JSON utility and rule compiler
SHALL retain their respective `JSON bytes` and `rule bytes` limit locations.
Flow SHALL retain `definition bytes` and the root path `$`. The attempted
size SHALL count all original bytes including whitespace.

#### Scenario: A padded rule has a warm cache entry

- **WHEN** a valid rule is cached and an equivalent padded text exceeds the same configured byte limit
- **THEN** cached compilation returns the same error as validation and direct compilation without changing the cache

#### Scenario: An invalid graph is too long

- **WHEN** the raw definition exceeds its limit and also fails decoding or graph validation
- **THEN** Flow returns the root byte error without calling a factory

### Requirement: Facts own bounded cleanup

A `Fact` SHALL release its JSON data with bounded call stack use regardless of
construction method, validation or engine ownership. Dropping a batch SHALL NOT
request or convert additional items for cleanup. The engine SHALL retain the
existing admission order and indexed errors.

#### Scenario: Borrowed fact outlives a rejected check

- **WHEN** a borrowed fact with an excessively deep data object fails preflight
- **THEN** its data remains untouched until the owner releases the fact
- **AND** automatic destruction completes without stack overflow

#### Scenario: A batch ends before a deeply nested item

- **WHEN** an owned check or execution batch is dropped unopened, after a requested prefix or on the first error
- **THEN** already constructed facts in the unused tail are safely released without requesting further items
- **AND** an earlier error keeps its original code and path

#### Scenario: Host takes the original fields

- **WHEN** a consumer calls `Fact::into_parts`
- **THEN** the type, identity and JSON value are moved in that order without copies
- **AND** the caller owns the returned value and the serialized fact format remains unchanged

### Requirement: Decision identities are charged before copying

A selected record or command SHALL admit borrowed fact identities before
copying their strings into owned output. Each record SHALL consume its
compact JSON size once, using the field order and sorted keys of the public
record. A rejected write SHALL produce the same first excess, error location
and rule as encoding the owned record.

#### Scenario: One long ID is repeated under many names

- **WHEN** a hit has several bindings and its encoded record exceeds the remaining budget
- **THEN** no owned copies of the rejected binding strings are made
- **AND** all selected hit notifications precede the terminal error and the rejected hit runs no actions

#### Scenario: An earlier action fails before another selected record

- **WHEN** the first selected record fits and its action fails
- **THEN** no later record can mask that error
- **AND** completed actions alone receive action notifications

#### Scenario: A command repeats admitted bindings

- **WHEN** a command would exceed the remaining budget before rendering its arguments
- **THEN** command count admission takes precedence and an oversized envelope skips argument evaluation
- **AND** a successful command consumes the full record once and leaves final decision validation unchanged

### Requirement: Transport depth is independent of local admission

Encoding a complete JSON envelope SHALL NOT change local rule or Flow
admission limits, execution counters, ownership, disposal or the behavior
of ordinary serialization. Borrowed encoding SHALL stop traversal at the
first excessive container even on an unchecked deep input.

#### Scenario: A local value needs the full depth allowance

- **WHEN** a fact data object or a message payload uses 127 containers within its own budget
- **THEN** local admission and execution continue to succeed
- **AND** a rejected transport envelope leaves the original value reusable

#### Scenario: Unchecked deep input is released

- **WHEN** an unchecked fact, message or variable contains 20,000 nested containers
- **THEN** bounded encoding returns a limit error and the owner can still safely release it

### Requirement: Retained rule variable bytes

Rule `limits::Run.max_vars_bytes` SHALL default to 33,554,432 bytes and
bound the sum of compact JSON lengths of owned lazy variable results in one
candidate or one action. The engine SHALL charge only the first successful
store of each source, without keys or outer framing. It SHALL exclude borrowed
immutable fact and payload values and SHALL check before cloning a projection
of a local result. The limit SHALL be independent of per-value, function call,
input, decision and Flow variable limits.

#### Scenario: Exact fit and excess

- **WHEN** a store brings the total to the configured maximum
- **THEN** the store succeeds, and a subsequent store beyond the maximum fails with `ResourceLimitExceeded`, limit location `variable bytes` and the offending declaration's expression path

#### Scenario: Reuse, borrowing and short circuit

- **WHEN** a source is read repeatedly or through aliases, another declaration borrows a fact field or static payload and a third declaration is skipped
- **THEN** only the owned source value is charged once and the skipped declaration causes no call or charge

#### Scenario: Fresh scope and shared plan

- **WHEN** evaluation advances to another candidate, prefix, action, batch item or execution
- **THEN** previous variable byte usage is discarded even for sparse resets, and each engine applies its own runtime limit when using a cached plan

#### Scenario: Nested failure

- **WHEN** evaluation of an outer variable demands an inner variable and storing the inner result exceeds the variable budget
- **THEN** the error identifies the inner declaration and rule through ordinary execution, observation, explanation and the Flow decision cause

#### Scenario: Earlier failure

- **WHEN** the source expression fails evaluation or exceeds a per-value or host limit before a result is available
- **THEN** that failure wins and later expressions are not evaluated

### Requirement: Pending expression bytes

Rule `limits::Compile` and `limits::Run` SHALL each provide an independent
`max_pending_bytes`, defaulting to 16 MiB and 32 MiB respectively.
An explicit `usize::MAX` SHALL disable this extra check for its own phase.
For finite settings each expression evaluation SHALL bound the compact JSON
bytes of owned values waiting for a right operand, later argument or later
array item. Borrowed leaves SHALL cost zero. Suspended constructed arrays
SHALL include brackets, separators and the owned parts of their elements.
An unfinished group SHALL count accepted operands only. Charges SHALL end on
resumption or failure.

#### Scenario: Finite defaults

- **WHEN** a static payload expression or runtime expression would retain more than its default budget
- **THEN** the evaluator returns ResourceLimitExceeded for `pending bytes` at the original expression before evaluating the next operand
- **AND** the other phase and subsequent independent evaluations retain their own limits

#### Scenario: Admitted and explicitly configured workloads

- **WHEN** the pending budget admits every suspension or the host explicitly disables it
- **THEN** results, first errors, source locations, short circuits and host calls are preserved
- **AND** zero allows borrowed leaves but rejects positive pending charges

#### Scenario: Release and transfer

- **WHEN** a child group resumes or its result becomes a pending operand
- **THEN** only the current live contributions are charged, with equality allowed, no duplication and no carry-over to another evaluation

#### Scenario: Admission order

- **WHEN** an evaluated operand must wait and would exceed the live budget
- **THEN** earlier value, depth and argument checks take precedence, otherwise the engine returns ResourceLimitExceeded for `pending bytes` at the current source before evaluating the next operand

#### Scenario: Cache isolation

- **WHEN** compilers share a cache but differ in pending byte settings
- **THEN** the compile budget participates in cache identity while the run budget remains local to each engine

### Requirement: Cumulative binding materialization is bounded

Each independent rule execution SHALL enforce `run.max_total_bindings` (default 1,000,000) on the sum of all reached pattern outputs across enabled rules before policy selection. The measured quantity SHALL equal `Stats.bindings` on success. The initial seed, rejected candidates, temporary candidate handles and empty outputs SHALL cost zero. Retained `exists` and `not` rows SHALL count once per surviving prefix.

#### Scenario: Product or retained batch crosses the remaining limit

- **WHEN** an independent predicate selects candidates or retains a batch of quantified prefixes
- **THEN** the matcher checks the entire row count before reserving output or extending or cloning prefixes
- **AND** a zero-size output can succeed at the exact limit

#### Scenario: Ordered matching reaches a productive candidate

- **WHEN** a scan or indexed join produces a row
- **THEN** the matcher checks admission before constructing that row and stops at the first rejected row
- **AND** earlier visit or evaluation errors retain precedence

#### Scenario: Local and cumulative constraints compete

- **WHEN** both limits reject the same admission
- **THEN** the per-pattern partial binding error wins
- **AND** a cumulative-only rejection or checked addition overflow reports ResourceLimitExceeded for bindings at the original rule and pattern index without a partial decision, policy selection or action callbacks

#### Scenario: Plans are reused for independent requests

- **WHEN** a cached plan is used with different runtime limits or multiple batch items
- **THEN** each execution starts at zero with its own ceiling and retains the existing visit, hit and decision semantics for accepted runs

### Requirement: Exact final decision accounting

The runtime MAY reuse previously measured bytes of immutable decision records. It SHALL account for all JSON delimiters, record separators, final facts and statistics and preserve the original diagnostic at the first excess compact wire write.

#### Scenario: Admitted records followed by a final limit

- **WHEN** all records fit but the completed decision may exceed its limit
- **THEN** exact equality is accepted and an overrun reports the same resource, byte count and location as full decision serialization
- **AND** no action, function, selection or observer callback runs again
