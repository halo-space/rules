## MODIFIED Requirements

### Requirement: execution is atomic

The engine SHALL return either a complete `Decision` or an error. If any
selected action fails, no partial events, invocations, updates, or facts SHALL
be returned as a successful result.

#### Scenario: action failure discards staged output

- GIVEN a selected rule with a successful event followed by a failing action
- WHEN the engine executes the rule
- THEN execution returns an action error
- AND no successful `Decision` containing the earlier event is produced

### Requirement: action visibility is deterministic

Matching SHALL complete against the input Fact snapshot before selected
actions execute. Actions in execution order SHALL observe earlier successful
assignments in the same execution.

#### Scenario: assignment is visible to a later action

- GIVEN a selected rule with an assign action followed by an event template
- WHEN the rule executes
- THEN the event template observes the assigned value
