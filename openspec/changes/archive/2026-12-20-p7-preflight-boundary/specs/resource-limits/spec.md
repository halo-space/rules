# Resource limits

## ADDED Requirements

### Requirement: Deterministic input checks are available before execution

The rules Engine SHALL expose a check that validates Fact shape, identity,
count, per-Fact bytes and aggregate input bytes using its effective limits. The
Flow Runner SHALL expose a check that validates the initial Message bytes and
one pending admission using its effective limits.

#### Scenario: Invalid input is rejected before work starts

- **WHEN** a Fact or initial Message necessarily exceeds an entry limit
- **THEN** the check returns the same resource or input error as execution
- **AND** no matcher, component, observer start, or action is invoked

### Requirement: Preflight does not predict dynamic budgets

The checks SHALL NOT claim to validate candidate visits, bindings, fan-out,
joins, component calls, actions, completions or final output size. Those limits
remain enforced during execution.

#### Scenario: Dynamic output depends on execution

- **WHEN** an input passes preflight but a component emits too many branches
- **THEN** execution enforces the dynamic limit and preflight remains successful
