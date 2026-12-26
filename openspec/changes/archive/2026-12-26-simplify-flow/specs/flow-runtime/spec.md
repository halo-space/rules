## MODIFIED Requirements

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

### Requirement: Flow limits have phase ownership

Runner::build_with SHALL accept one Flow Limits. Only compile SHALL bound definition bytes, nodes and edges. The plan SHALL retain only run settings for messages, buffers, pending work, concurrency, steps and completions. Runner::limits SHALL return that run group. Run options SHALL respect the plan ceiling. Decision nodes SHALL retain their own rules compiler limits.

#### Scenario: Graph fits but a run cannot start

- **WHEN** a graph is within compile limits but the pending limit is zero
- **THEN** compilation succeeds and the initial admission fails before component invocation

## ADDED Requirements

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL check only the message and initial pending capacity.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once
