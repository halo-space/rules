# Spec: Action Registry M6

## ADDED Requirements

### Requirement: registered invoke action runs handler

The runtime SHALL call a registered handler for a matching `invoke` action.

#### Scenario: invoke registered handler

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- AND an engine with `risk.notify` registered
- WHEN `Engine::execute` is called
- THEN the handler receives rendered args
- AND output invocations contains the handler output

### Requirement: missing invoke handler fails

The runtime SHALL reject `invoke` execution when no handler is registered.

#### Scenario: invoke without handler

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- AND an engine without `risk.notify` registered
- WHEN `Engine::execute` is called
- THEN execution fails with `InvokeActionNotRegistered`
