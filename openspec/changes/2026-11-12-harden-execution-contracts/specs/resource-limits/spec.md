## ADDED Requirements

### Requirement: compilation limits aggregate rule structure

The compiler SHALL enforce caller-configured limits for rules, patterns, and
actions before returning a compiled Plan.

#### Scenario: rule count exceeds the limit

- GIVEN a rule set with more rules than `Limits.max_rules`
- WHEN it is compiled
- THEN compilation returns `ResourceLimitExceeded`

### Requirement: execution limits output growth

The runtime SHALL enforce caller-configured limits for facts, events,
invocations, updated facts, and serialized decision bytes.

#### Scenario: event output exceeds the limit

- GIVEN an execution that would append more events than `Limits.max_events`
- WHEN actions run
- THEN execution returns `ResourceLimitExceeded`
- AND no successful partial Decision is returned
