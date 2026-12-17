# engine Specification

## Purpose

Define the primary Engine construction and execution contract for Canonical
JSON Rule IR and Facts.

## Requirements
### Requirement: Engine can be built from JSON Rule IR

The library SHALL provide `Engine::from_json(input)` as the primary public
constructor for JSON Rule IR.

#### Scenario: valid JSON rule set

- GIVEN a JSON Rule IR document with a schema version, id, and rules array
- WHEN `Engine::from_json` is called
- THEN it returns an `Engine`

#### Scenario: invalid JSON

- GIVEN a syntactically invalid JSON document
- WHEN `Engine::from_json` is called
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
- WHEN `Engine::from_json` is called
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

Plan construction SHALL evaluate each payload exactly once in declaration order under compile limits, allowing references only to earlier payloads. Invalid expressions, type mismatches and evaluation errors SHALL fail construction at the original declaration. Scan, actions and incremental matching SHALL share immutable prepared values.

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
