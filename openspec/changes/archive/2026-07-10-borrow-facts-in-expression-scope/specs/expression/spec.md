# Spec: Borrowed Fact Expression Scope

## ADDED Requirements

### Requirement: runtime scopes borrow bound facts

Matcher and Executor SHALL add bound Facts to expression Scope by reference and
SHALL NOT clone complete Fact data merely to construct a Scope.

#### Scenario: Alpha evaluation of a large fact

- GIVEN a Fact with a large object in data
- WHEN an Alpha predicate reads one nested field
- THEN Scope borrows the Fact
- AND only the resolved expression value is cloned

### Requirement: borrowed fact paths preserve projection semantics

Fact-backed Scope paths SHALL preserve envelope, flattened data, explicit data,
missing-field, and invalid-traversal behavior from the owned projection.

#### Scenario: envelope and flattened fields

- GIVEN a bound order Fact
- WHEN expressions read `order.id`, `order.type`, and `order.amount`
- THEN the first two values come from the Fact envelope
- AND amount comes from Fact data

#### Scenario: explicit data path

- GIVEN Fact data containing fields named `id` and `type`
- WHEN expressions read `order.data.id` and `order.data.type`
- THEN the values come from business data rather than the envelope

#### Scenario: missing nested field

- GIVEN an object Fact without a requested field
- WHEN the field is read
- THEN the result is null

### Requirement: whole-root access preserves its value

A root-only Path backed by a Fact SHALL produce the same projected JSON object
as the previous runtime representation.

#### Scenario: whole binding in an action

- GIVEN an event payload expression `{{order}}`
- WHEN the action renders
- THEN the result contains flattened data plus envelope `id`, `type`, and
  canonical `data`

### Requirement: action sequencing remains visible

Executor SHALL create each action Scope from the current Context facts so later
actions observe earlier assign changes without retaining a borrow across fact
mutation.

#### Scenario: event after assign

- GIVEN assign updates `order.status`
- AND the next action emits `{{order.status}}`
- WHEN actions execute in order
- THEN the event contains the updated status

### Requirement: fact projection is not a matcher responsibility

Generic Fact path resolution and whole-root projection SHALL be owned by the
expression Scope/evaluator boundary and SHALL NOT be exported by Matcher.

#### Scenario: Executor expression evaluation

- GIVEN an Executor action with bound facts
- WHEN it creates a Scope
- THEN it uses the expression Scope Fact API
- AND it does not import a projection helper from Matcher
