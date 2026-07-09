# Spec: Action Executor M5

## ADDED Requirements

### Requirement: assign action updates bound facts

The runtime SHALL execute `assign` actions against bound facts selected by hit
policy.

#### Scenario: assign risk level

- GIVEN a matching order rule with `assign` target `order.riskLevel`
- WHEN `Engine::execute` is called with a matching order fact
- THEN output facts contain `riskLevel`
- AND output updated facts contains the changed path

### Requirement: event action appends events

The runtime SHALL execute `event` actions and append events to output.

#### Scenario: event risk event

- GIVEN a matching order rule with an `event` action
- WHEN `Engine::execute` is called with a matching order fact
- THEN output events contains the produced event

### Requirement: invoke action requires registry

The runtime SHALL reject `invoke` execution until a registry is configured.

#### Scenario: invoke without registry

- GIVEN a matching rule with an `invoke` action
- WHEN `Engine::execute` is called
- THEN execution fails with `InvokeActionNotRegistered`
