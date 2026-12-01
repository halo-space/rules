## ADDED Requirements

### Requirement: components receive generic execution metadata

Every component invocation MUST receive an execution context exposing the
immutable business variables, current node id, one-based step, and a
cooperative control check.

The control check MUST return the same cancellation or deadline error that the
Runner would return at the current node boundary.

#### Scenario: component checks cancellation during work

- **GIVEN** a component receives an execution context with a cancellation token
- **WHEN** it calls the context check after cancellation
- **THEN** it receives `Cancelled` with the current node and step

#### Scenario: existing business variables remain available

- **GIVEN** a caller provides variables through `run_with`
- **WHEN** a component reads the execution context
- **THEN** it observes the same variables
