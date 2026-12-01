## ADDED Requirements

### Requirement: observer callbacks are deterministic

The engine SHALL expose an optional synchronous observer whose callbacks occur
in execution order and cannot change the decision.

#### Scenario: observer sees a selected hit and completion

- GIVEN a rule that produces one selected hit
- WHEN the engine executes with an observer
- THEN the observer receives the start callback, hit callback, and completion
  callback in that order

### Requirement: observer sees failures

The engine SHALL notify the observer when execution fails after execution has
started.

#### Scenario: observer sees an action failure

- GIVEN a selected rule with a failing action
- WHEN the engine executes with an observer
- THEN the observer receives a failure callback
- AND no completion callback is emitted
