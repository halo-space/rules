# Spec: Runtime Execution Boundaries

## ADDED Requirements

### Requirement: execution fact count is bounded

The Engine SHALL reject an execution before building Memory when the caller
provides more Facts than `max_facts`.

#### Scenario: oversized fact input

- GIVEN an Engine with an explicit fact limit
- AND an input containing one Fact beyond that limit
- WHEN `Engine::execute` is called
- THEN execution fails with `ResourceLimitExceeded`
- AND no Memory index or partial Output is built

### Requirement: aggregate matcher candidate visits are bounded

The matcher SHALL bound candidate visits across all rules in one execution,
including condition inspection and execution-local Join lookup construction.

#### Scenario: fallback Join exceeds candidate visits

- GIVEN a Join whose key type requires ordered fallback scanning
- AND matching would inspect more candidates than `max_candidate_visits`
- WHEN the Engine executes
- THEN execution fails with `ResourceLimitExceeded`
- AND the error identifies the active rule

### Requirement: new execution limits do not change Plan Cache identity

Fact and candidate-visit limits SHALL be held by each Engine and SHALL NOT
participate in Plan Cache identity.

#### Scenario: Engines use different candidate budgets

- GIVEN the same Rule JSON and compilation limits
- WHEN two Engines use different candidate-visit limits with one Plan Cache
- THEN both Engines reuse one Plan
- AND each execution applies its own candidate-visit limit
