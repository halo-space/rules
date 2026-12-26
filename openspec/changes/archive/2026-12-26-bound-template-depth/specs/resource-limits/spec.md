## ADDED Requirements

### Requirement: Rendered action data has a structural ceiling

The engine SHALL bound each rendered event payload and command argument object to 127 JSON containers along any path. The root object and every nested array or object count once. Scalars, including interpolated strings, and the surrounding decision records SHALL add no depth to that object.

#### Scenario: A whole expression fits exactly

- **WHEN** the root object and 62 nested containers enclose a permitted 64-container expression result
- **THEN** the 127-container object is accepted if the other budgets permit it
- **AND** the expression value budget applies only to the expression result

#### Scenario: A whole expression exceeds the structural ceiling

- **WHEN** an evaluated value fits its own limits but would create a 128th container in the rendered object
- **THEN** rendering fails before charging that value's output bytes or evaluating later fields or actions
- **AND** the error reports ResourceLimitExceeded, the template depth limit, the rule ID and the template insertion path
- **AND** a Flow decision node retains the rule error as its source

#### Scenario: An earlier limit fails

- **WHEN** the action quota is exhausted or the expression itself violates a limit
- **THEN** that earlier error retains its existing precedence and diagnostics
- **AND** later executions receive fresh budgets
