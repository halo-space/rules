# engine Specification

## Purpose

Define the primary Engine construction and execution contract for Canonical
JSON Rule IR and Facts.
## Requirements
### Requirement: Engine can be built from JSON Rule IR

The library SHALL provide `Engine::build(input)` as the primary public
constructor for JSON Rule IR.

#### Scenario: valid JSON rule set

- GIVEN a JSON Rule IR document with a schema version, id, and rules array
- WHEN `Engine::build` is called
- THEN it returns an `Engine`

#### Scenario: invalid JSON

- GIVEN a syntactically invalid JSON document
- WHEN `Engine::build` is called
- THEN it returns an error with code `InvalidJson`

### Requirement: Engine can execute facts

The library SHALL provide `Engine::execute(facts)` as the primary public
execution entry.

#### Scenario: M1 execution

- GIVEN a valid `Engine`
- AND a list of facts
- WHEN `execute` is called
- THEN it returns a `Decision`
- AND the decision contains the rule set id
- AND the decision preserves the input facts

### Requirement: duplicate rule ids are rejected

The compiler SHALL reject duplicate rule ids in one JSON Rule IR document.

#### Scenario: duplicate rule id

- GIVEN a JSON Rule IR document with two rules using the same id
- WHEN `Engine::build` is called
- THEN it returns an error with code `DuplicateRuleId`

### Requirement: bindings count all materialized pattern outputs

Stats SHALL sum each reached pattern's output length across rules before policy selection.

#### Scenario: a later pattern eliminates all bindings

- **WHEN** two bindings reach the second pattern and none survive
- **THEN** bindings is two and hits is zero

### Requirement: source errors carry original locations

Compilation, Fact validation, match, var and action failures SHALL identify their phase and source path when available. Flow decision errors SHALL preserve the typed rule cause.

#### Scenario: filtered rule precedes failing rule

- **WHEN** a disabled rule precedes an invalid condition
- **THEN** the path uses the original rule and pattern indices

### Requirement: prepare static payloads once per plan

Plan construction SHALL evaluate each payload exactly once in declaration order under compile limits, allowing references only to earlier payloads. Invalid expressions, type mismatches and evaluation errors SHALL fail construction at the original declaration. Matching and actions SHALL share immutable prepared values.

#### Scenario: invalid arithmetic

- **WHEN** an expression divides by zero
- **THEN** construction fails in the compile phase at the payload expression
- **AND** no plan enters the cache

#### Scenario: repeated execution

- **WHEN** the same plan runs with different facts
- **THEN** static values are reused while fact-dependent variables remain isolated

### Requirement: Definition validation and inspection

Validation SHALL return the same compile diagnostics as construction. Inspection SHALL describe enabled rule dependencies, declared payload dependencies, disabled identifiers, fact types, modes, reads, calls, writes, events and commands without evaluating expressions again.

#### Scenario: Invalid disabled rule

- **WHEN** validation finds an invalid reference in a disabled rule
- **THEN** the error code, rule and path match construction

#### Scenario: Inspect a reusable plan

- **WHEN** inspection is repeated on a plan with payloads, vars and nested action templates
- **THEN** dependency ordering is deterministic and no function or action is executed

### Requirement: Single-pass explanation

Explanation SHALL return the normal Decision plus ordered rule outcomes, reached pattern counts, raw hits and selected counts. It SHALL distinguish disabled rules, missing facts, failed conditions or joins, negative matches and policy filtering. Ordinary execution SHALL avoid collecting these rows.

#### Scenario: Partial policy selection

- **WHEN** first policy selects one of several bindings in the same rule
- **THEN** the explanation reports both counts and the policy suppression without executing rejected actions

#### Scenario: A pattern removes every binding

- **WHEN** a reached pattern produces no bindings
- **THEN** the summary identifies the stopping pattern and omits subsequent patterns

#### Scenario: Failure during explanation

- **WHEN** matching, policy, actions or output validation fail
- **THEN** explanation returns the same error as execution without partial output

### Requirement: Independent rule batches

Engine::batch SHALL evaluate one input per request, in input order, with separate execution limits, facts and results. A failed item SHALL NOT invalidate later items.

#### Scenario: Stop at first error

- **WHEN** a consumer collects results up to the first failure
- **THEN** no later input is evaluated

#### Scenario: Multiple facts

- **WHEN** an item contains several facts
- **THEN** those facts participate in a single decision isolated from other items

### Requirement: Structured rule definitions

An Engine or Compiler SHALL accept an owned JSON value, enforce the compact rule byte limit before compiling expressions and use the same normalization, validation and error paths as the corresponding compact JSON text. The text entry SHALL retain raw byte and duplicate-key validation.

#### Scenario: Invalid rule reference

- **WHEN** equivalent structured and textual rules refer to an unknown binding
- **THEN** the same rule identifier, error code and source path are reported

#### Scenario: Structured rule budget

- **WHEN** a compact definition fits exactly, or exceeds the byte limit by one byte
- **THEN** both input forms accept the boundary or reject the excess before preparing payloads

### Requirement: Failed rule explanation

On failure Engine::explain SHALL retain the original execution error and bounded, ordered source positions and counts for reached patterns only. A pattern interrupted during evaluation SHALL have no completed binding count. No Decision or business data SHALL be returned as a partial result.

#### Scenario: Matching aborts

- **WHEN** a reached pattern fails before producing a result
- **THEN** its position is included, later patterns are absent and the error matches ordinary execution

### Requirement: Declared and reached patterns

Stats.patterns SHALL count declarations in enabled rules. Successful explanation SHALL expose the reached count derived from recorded rows.

#### Scenario: First pattern stops matching

- **WHEN** the first pattern of a two-pattern rule rejects every candidate
- **THEN** the declared count is two and the reached count is one

### Requirement: Single execution lifecycle

Input conversion and validation SHALL precede observation. After start the engine SHALL publish selected hits before any actions, report only completed actions and send exactly one terminal notification after success or failure. Explaining and ordinary execution SHALL preserve error order.

#### Scenario: Failure after an action

- **WHEN** a later action or final decision validation fails
- **THEN** prior completed actions are observed, the original error is reported once and completion is omitted

### Requirement: Decision command and selection fields

`Decision.commands` SHALL contain the ordered command array. `Stats.selected`
SHALL count post-policy matches, `Stats.hits` all hits and `Stats.commands`
emitted commands. JSON SHALL require `commands` and `stats.selected` with
no aliases or defaults for replaced fields.

#### Scenario: One selected hit emits two commands

- **WHEN** a first policy selects one of two hits with two invoke actions
- **THEN** the JSON has two commands, two hits, one selection and a command count of two
- **AND** replacing either required key with its previous name fails deserialization

#### Scenario: Decision budget at the exact serialized length

- **WHEN** a caller sets the limit to the compact size of the renamed decision
- **THEN** that size succeeds and one byte less fails

### Requirement: Single-pass rule diagnostics

Ordinary and observed execution SHALL produce the same decision counters without building explanation rows. The declared enabled pattern count SHALL be prepared with the plan. Hits SHALL borrow rule metadata until an owned result is needed. Explanation SHALL record only reached patterns and SHALL NOT repeat matching or actions.

#### Scenario: Admission fails

- **WHEN** an explained input fails conversion or validation
- **THEN** execution creates no per-rule rows and returns the same error with no reached steps

#### Scenario: A mixed decision

- **WHEN** a policy selects some hits with assignments, events and commands
- **THEN** summary counters correspond to the committed results, completion receives those counters, and explanation preserves declaration order and policy counts

### Requirement: Shared observer identities

The built-in collector SHALL use owned Arc<str> rule IDs for hit and action
events and SHALL share the compiled ID across all events for that rule.
Engine dispatch SHALL use observer::Rule carrying the borrowed shared ID.
Observer::on_rule SHALL forward by default to exactly one existing on_hit or
on_action callback, without allocating an owned event for custom observers.
The collector SHALL preserve borrowed Observer callbacks, the event slice, notification
order, action indices, and the original success or failure. Decision records
and their JSON representation SHALL remain unchanged.

#### Scenario: Many selected hits before rejection

- **WHEN** many hits of a single rule are selected before its first decision record fails the byte limit
- **THEN** each selected hit is recorded in order with one shared ID and a single terminal error follows

#### Scenario: Repeated actions and collector reuse

- **WHEN** multiple rules complete actions and the collector is reused
- **THEN** each action records its current rule and index, all notifications of the same compiled rule share storage, and prior events are unchanged
- **AND** a cloned event remains readable after dropping the engine and collector

### Requirement: Borrowed match batches

Observed execution SHALL offer read-only batches after complete matching and
after successful policy selection, without materializing extra owned bindings
or changing previous observer notifications, engine limits or decisions.

#### Scenario: A policy discards a binding

- **WHEN** an observer requests both batches
- **THEN** it can distinguish rule IDs and named input positions before policy selection from the ordered selected bindings before actions
- **AND** the existing per-hit notifications still describe only selected hits

#### Scenario: Execution fails

- **WHEN** a policy conflict prevents selection
- **THEN** matching is observable and no selection batch is produced
- **AND** a later action failure keeps both batches and only completed action notifications
