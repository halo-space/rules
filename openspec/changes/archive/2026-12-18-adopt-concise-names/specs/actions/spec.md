## MODIFIED Requirements

### Requirement: invoke action appends a command

The runtime SHALL render `invoke` args and append a command to decision without
calling host code.

#### Scenario: invoke command

- GIVEN a matching rule with an `invoke` action
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains the rendered command

### Requirement: invoke emits a directed command

The runtime SHALL render a matching `invoke` action into a command
without calling host code.

#### Scenario: invoke command emitted

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- WHEN `Engine::execute` is called
- THEN `Decision.commands` contains `risk.notify`
- AND the command contains rendered args, source rule ID, and matched bindings
