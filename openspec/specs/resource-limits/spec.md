# resource-limits Specification

## Purpose

Define configurable compilation and execution boundaries that fail explicitly
without truncating successful rule decision or changing Plan semantics.
## Requirements
### Requirement: engine construction has finite default limits

The engine SHALL apply finite compilation and execution resource limits when
constructed through `Engine::from_json` or `Engine::from_json_cached`.

#### Scenario: existing construction API

- GIVEN valid Rule JSON within the default resource limits
- WHEN the caller uses `Engine::from_json(json)`
- THEN construction succeeds without additional configuration
- AND later execution uses the default execution limits

### Requirement: callers can select explicit limits

The engine SHALL expose one strongly typed `Limits` value for overriding
compilation and execution boundaries without placing operational configuration
in Rule JSON.

#### Scenario: small execution budget

- GIVEN a valid rule that can create more bindings than a caller permits
- WHEN the caller constructs the Engine with explicit limits
- THEN execution applies that caller-provided binding limit

### Requirement: expression compilation is bounded

The compiler SHALL reject an expression before accepting its AST when source
bytes, tokens, parser nesting, AST nodes, or AST depth exceed the configured
maximum.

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

### Requirement: candidate snapshots reproduce current limit results

The test candidate SHALL enforce max_facts on insert and SHALL account for
max_visits, max_bindings, and max_hits in canonical settling order.

#### Scenario: Alpha matches exceed binding limit

- GIVEN one supported Alpha path matches more Facts than max_bindings
- WHEN the candidate snapshot is settled
- THEN it fails with ResourceLimitExceeded
- AND the rule id and attempted boundary match scan semantics

### Requirement: production integration waits for propagation-time bounds

The incremental matcher SHALL remain test-only until actual predicate propagation
work is bounded when it occurs rather than only during later settling.

#### Scenario: candidate visit limit is small

- GIVEN inserts would evaluate more Alpha paths than the configured work budget
- WHEN M9.4.4 is reviewed for production integration
- THEN the backend is not switched
- AND propagation-time accounting is required by a later OpenSpec

### Requirement: prefix boundaries use existing limits

The candidate SHALL enforce max_bindings after each successful Pattern prefix
and SHALL enforce max_hits after each completed Rule before applying hit policy.

#### Scenario: intermediate prefix exceeds binding limit

- GIVEN a first Pattern creates more bindings than max_bindings
- WHEN the candidate settles that Pattern
- THEN it returns ResourceLimitExceeded
- AND it does not continue to later Patterns

### Requirement: candidate and scan limit results remain comparable

For supported fixtures, canonical settling SHALL report the same configured
candidate-visit and aggregate-hit boundary as ScanOracle.

#### Scenario: Join expansion exceeds candidate budget

- GIVEN a multi-Pattern Join requires more candidate visits than allowed
- WHEN both models settle
- THEN both return ResourceLimitExceeded
- AND neither truncates successful decision

### Requirement: quantified candidate accounting short-circuits

Canonical candidate-visit accounting SHALL stop at the first quantified witness
or strict error and SHALL NOT charge suppressed later candidates.

#### Scenario: exists witness precedes an error candidate

- GIVEN an exists Pattern whose first candidate matches
- AND a later candidate would error
- WHEN the candidate snapshot is settled with a tight visit budget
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

The engine SHALL enforce max_calls before custom dispatch and max_call_bytes on cumulative compact JSON return values. Returned containers SHALL respect max_expression_depth. Compilation and each invocation of the engine SHALL have separate budgets, with one shared budget across all scopes within that phase.

#### Scenario: Matching exhausts the budget

- **WHEN** the last allowed call is made during matching and an action needs another call
- **THEN** the action fails with ResourceLimitExceeded before the callback runs

#### Scenario: Payload and run limits

- **WHEN** preparing static payloads consumes the compilation budget exactly
- **THEN** each later execution begins with a full independent budget

#### Scenario: Excess result

- **WHEN** the next custom result exceeds the byte or depth bound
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
