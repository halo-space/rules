## ADDED Requirements

### Requirement: Bounded Flow admission and staging

Pending work, waiting join parts and completions SHALL share the existing retained message budget. Each active join part SHALL occupy a pending slot. The assembled message SHALL pass normal message limits. A parallel group SHALL retain at most max_buffer_bytes of additional staged messages and SHALL NOT start a step beyond max_steps.

#### Scenario: Join exceeds the message limit

- **WHEN** valid input messages would create an oversized aggregate message
- **THEN** the join component is not called and the run fails with a resource limit error

#### Scenario: Excess width

- **WHEN** requested concurrency exceeds the plan limit
- **THEN** execution fails before any component runs
