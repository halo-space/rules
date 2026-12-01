## ADDED Requirements

### Requirement: runtime errors expose execution context

Flow execution errors SHALL expose the node id and one-based execution step
when they occur while a Work item is running.

#### Scenario: component failure identifies node and step

- GIVEN a component that returns `ComponentExecution`
- WHEN the Runner executes the component
- THEN the error exposes that node id
- AND the error exposes the execution step
- AND the error code remains `ComponentExecution`

#### Scenario: route contract failure identifies node and step

- GIVEN a component that emits an undeclared route
- WHEN the Runner validates the emission
- THEN the error exposes that node id and step
- AND the error code remains `UnsupportedRoute`
