## ADDED Requirements

### Requirement: failures carry a stable location

Compilation and execution errors SHALL expose an optional stable location for
the rule, pattern, or action that produced the error.

#### Scenario: action failure identifies its action path

- GIVEN an action that fails during execution
- WHEN the engine returns the error
- THEN the error includes the rule id and action path when available

### Requirement: decisions expose execution statistics

Successful decisions SHALL expose execution-local deterministic counters for
matching and action execution.

#### Scenario: successful execution reports counters

- GIVEN a rule set that produces one selected hit
- WHEN it executes successfully
- THEN the Decision contains selected-hit and action counters
