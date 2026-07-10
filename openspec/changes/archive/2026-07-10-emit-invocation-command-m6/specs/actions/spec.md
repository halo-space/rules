# Spec: Invocation Command M6

## ADDED Requirements

### Requirement: invoke emits a directed command

The runtime SHALL render a matching `invoke` action into an invocation command
without calling host code.

#### Scenario: invoke command emitted

- GIVEN a matching rule with an `invoke` action named `risk.notify`
- WHEN `Engine::execute` is called
- THEN output invocations contains `risk.notify`
- AND the command contains rendered args, source rule ID, and matched bindings

### Requirement: invoke has no external side effects

The runtime SHALL NOT dispatch invocation commands to external handlers.

#### Scenario: execution needs no registry

- GIVEN a matching rule with an `invoke` action
- AND an engine created only from JSON Rule IR
- WHEN `Engine::execute` is called
- THEN execution succeeds without host handler registration
