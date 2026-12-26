## ADDED Requirements

### Requirement: Flow context roles have distinct public names

The Flow crate SHALL expose root `Vars` for caller-owned business variables and
`flow::Node` for one component invocation's node metadata and controls. The
component trait and registry handlers SHALL use `flow::Node`. No public
`Context` alias SHALL remain.

#### Scenario: A host supplies variables to a run

- **WHEN** the host calls `run_with` or `batch_with`
- **THEN** it supplies `Vars` and the runner preserves those values per item

#### Scenario: A component reads its invocation

- **WHEN** a component executes
- **THEN** it receives `flow::Node` and can read variables, node id, step and
  cooperative controls from that value

### Requirement: Renaming does not alter runtime behavior

The rename SHALL preserve variable lookup, serialization, batch isolation,
node metadata, cancellation and deadline behavior.

#### Scenario: Two batch items use different variables

- **WHEN** two `(Vars, Message)` inputs execute concurrently
- **THEN** each component observes only its own variables and existing ordering
  and error semantics remain unchanged
