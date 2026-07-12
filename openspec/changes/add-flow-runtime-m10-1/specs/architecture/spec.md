## ADDED Requirements

### Requirement: orchestration has an independent crate boundary

The repository SHALL keep flow definition, component construction, routing,
execution context, and scheduling in a separate `flows` crate and SHALL NOT add
them to the `rules` runtime or matcher modules.

#### Scenario: workspace dependencies are inspected

- **WHEN** the workspace package graph is inspected
- **THEN** `flows` depends on `rules`
- **AND** `rules` does not depend on `flows`

### Requirement: rule execution remains unchanged

Adding orchestration SHALL preserve Rule IR, `rules::Engine::execute`, matcher,
hit policy, action, output, error, and candidate Network behavior.

#### Scenario: existing caller executes rules directly

- **WHEN** an existing application constructs `rules::Engine` and executes Facts
- **THEN** it observes the same `rules::Output` and error behavior
- **AND** it does not construct or configure a flow runtime

### Requirement: flow names use module context

Public and internal flow types SHALL use concise role names qualified by their
crate or module and SHALL NOT repeat `Flow` or `Rule` where the containing
context already supplies that meaning.

#### Scenario: compiled orchestration types are referenced

- **WHEN** code names a compiled plan and execution context
- **THEN** it uses `flows::Plan` and `flows::Context`
- **AND** no compatibility aliases named `FlowPlan` or `FlowContext` exist

### Requirement: production flow files have one primary responsibility

Each production file in `flows` SHALL own one primary domain responsibility
and SHALL NOT combine definition parsing, component registry, compilation,
scheduling, decision adaptation, and unrelated tests in one file.

#### Scenario: routing execution changes

- **WHEN** a contributor changes FIFO scheduling behavior
- **THEN** the change is located in the run module
- **AND** definition parsing and decision compilation do not move into that file
