## MODIFIED Requirements

### Requirement: invoke action appends a command

The runtime SHALL render `invoke` args and append a command to decision without
dispatching that command. Argument expressions MAY use registered pure functions.

#### Scenario: invoke command

- GIVEN a matching rule with an `invoke` action
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains the rendered command

### Requirement: invoke emits a directed command

The runtime SHALL render a matching `invoke` action into a command
without invoking its external handler.

#### Scenario: invoke command emitted

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains `risk.notify`
- AND the command contains rendered args, source rule ID, and matched bindings

## ADDED Requirements

### Requirement: Action counts precede evaluation

When an action is reached in selected hit order, the runtime SHALL check
the next committed count against max_updates for assign, max_events for
event or max_commands for invoke. The check SHALL precede scope creation,
expression evaluation, registered callbacks, assignment, envelope sizing
and template rendering. It SHALL NOT inspect future actions. Counts SHALL
be independent per kind, shared across hits and reset for each execution.
Only committed items SHALL count or cause a successful action notification.

#### Scenario: No room for the current action

- **WHEN** an action with a registered function or invalid runtime expression has no remaining slot
- **THEN** it fails with ResourceLimitExceeded at its original rule and action index with the corresponding count limit
- **AND** no expression, callback, assignment or template work for that action occurs

#### Scenario: Earlier failures take precedence

- **WHEN** a reached action fails before a later action would exceed its limit
- **THEN** the earlier error is returned and no future action is admitted

#### Scenario: Last slot across hits

- **WHEN** two selected hits attempt the same kind of action with a limit of one
- **THEN** the first item commits and the second attempt fails without evaluating the second action
- **AND** observers receive both hit notifications, one successful action and a single terminal error with no partial decision

#### Scenario: Independent output counts

- **WHEN** an execution has exactly one available slot of each kind and completes one of each
- **THEN** all three actions succeed if the other limits allow them and the next execution starts with fresh counts
