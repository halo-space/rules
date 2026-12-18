# actions Specification

## Purpose

Define controlled `assign`, `event`, and `invoke` Action semantics, including
execution ordering and the boundary between rule evaluation and host effects.

## Requirements
### Requirement: assign action updates bound facts

The runtime SHALL execute `assign` actions against bound facts selected by hit
policy.

#### Scenario: assign risk level

- GIVEN a matching order rule with `assign` target `order.riskLevel`
- WHEN `Engine::execute` is called with a matching order fact
- THEN decision facts contain `riskLevel`
- AND decision updated facts contains the changed path

### Requirement: event action appends events

The runtime SHALL execute `event` actions and append events to decision.

#### Scenario: event risk event

- GIVEN a matching order rule with an `event` action
- WHEN `Engine::execute` is called with a matching order fact
- THEN decision events contains the produced event

### Requirement: invoke action appends a command

The runtime SHALL render `invoke` args and append a command to decision without
calling host code.

#### Scenario: invoke command

- GIVEN a matching rule with an `invoke` action
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains the rendered command

### Requirement: stateless matching uses one input snapshot

The runtime SHALL generate all selected hits before action execution and SHALL
NOT rematch conditions after `assign`.

#### Scenario: assign changes a later condition

- GIVEN rule A assigns a value required by rule B
- AND rule B did not match the input facts
- WHEN the engine executes
- THEN rule B is not activated in the same execution

### Requirement: actions observe prior assignments

Selected hits SHALL execute in policy order, and each action SHALL read the
current facts including prior assignments.

#### Scenario: selected hit reads an updated fact

- GIVEN rules A and B both match the input facts
- AND rule A executes before rule B and assigns a field
- WHEN rule B renders an event payload
- THEN the payload observes the value assigned by rule A

### Requirement: invoke emits a directed command

The runtime SHALL render a matching `invoke` action into a command
without calling host code.

#### Scenario: invoke command emitted

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains `risk.notify`
- AND the command contains rendered args, source rule ID, and matched bindings

### Requirement: invoke has no external side effects

The runtime SHALL NOT dispatch invocation commands to external handlers.

#### Scenario: execution needs no registry

- GIVEN a matching rule with an `invoke` action
- AND an engine created only from JSON Rule IR
- WHEN `Engine::execute` is called
- THEN execution succeeds without host handler registration

### Requirement: indexed targets compile into steps

The compiler SHALL validate assignment paths and store field and non-negative index steps in the Plan.

#### Scenario: invalid index

- **WHEN** a target contains a malformed index even on a disabled rule
- **THEN** compilation fails at the original target

#### Scenario: valid path references absent data

- **WHEN** an index is well formed but absent from the current array
- **THEN** assignment fails during execution

### Requirement: Writable path syntax

Assign targets SHALL use identifiers, quoted keys and non-negative integer indices on a bound fact. Expressions, optional steps, bare envelopes and root identity writes SHALL fail compilation.

#### Scenario: Arithmetic as a target

- **WHEN** an assign names o.price + 1 as its target
- **THEN** validation returns a target error before execution

#### Scenario: Quoted key

- **WHEN** a business key containing punctuation is written through a quoted subscript
- **THEN** subsequent reads using the same syntax see the update

### Requirement: Event provenance

Every decision event SHALL expose the originating rule_id as ruleId in JSON and count it against the decision budget before rendering.

#### Scenario: Same event name

- **WHEN** two rules emit events with the same name
- **THEN** consumers can identify both rules and an insufficient budget still rejects the entire decision
