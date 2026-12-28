# Spec: Stateless Engine over Incremental Matching M9.4

## ADDED Requirements

### Requirement: Engine execute remains stateless

`Engine::execute` SHALL create fresh runtime matching state for its input Facts
and SHALL discard that state after producing Output.

#### Scenario: Engine executes twice

- GIVEN one Engine backed by immutable incremental topology
- WHEN `execute` is called with two different Fact sets
- THEN each call starts from empty runtime state
- AND each Output depends only on its own input Facts

### Requirement: incremental internals do not change the primary API

M9.4 SHALL preserve `Engine::from_json(rule_json)?.execute(facts)?` as the
primary public construction and execution path.

#### Scenario: existing caller upgrades

- GIVEN a caller uses the current Engine API
- WHEN the internal matcher is replaced by an incremental backend
- THEN the caller does not need to construct network nodes or runtime state
- AND the returned public type remains `Output`

### Requirement: stateless actions do not feed matching

The stateless adapter SHALL freeze selected Hits before action execution and
SHALL NOT propagate action `assign` mutations back into matching during the
same `Engine::execute` call.

#### Scenario: assign would enable another rule

- GIVEN rule A assigns a value required by rule B
- AND rule B did not match the input snapshot
- WHEN the Engine executes through the incremental backend
- THEN rule B is not added to the selected Hit set in that execution

### Requirement: stateless execution validates the complete Fact batch first

Before any rule predicate is evaluated, `Engine::execute` SHALL enforce the
Fact-count limit and validate every Fact in the complete input batch.

#### Scenario: a later Fact is invalid

- GIVEN an earlier Fact could reach an expression error
- AND a later Fact has an invalid identity or data shape
- WHEN `Engine::execute` is called
- THEN the Fact validation error is returned before matching errors
- AND no incremental propagation has been exposed to the caller
