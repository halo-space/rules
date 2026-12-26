## MODIFIED Requirements

### Requirement: Flow messages have a bounded serialized size

Flow execution SHALL apply `Limits.run.max_message_bytes` to the serialized JSON
representation of every `Message`, including its payload and metadata.

#### Scenario: oversized entry message

- **WHEN** a run starts with a message whose serialized size exceeds
  `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`
- **AND** the entry component is not executed

#### Scenario: component grows a message beyond the limit

- **WHEN** a component returns a message whose serialized size exceeds
  `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`
- **AND** the oversized message is not queued or recorded as a completion

#### Scenario: message at the exact boundary

- **WHEN** a message's serialized size equals `max_message_bytes`
- **THEN** the message passes the message-size check
- **AND** normal route or completion handling continues

#### Scenario: metadata participates in the boundary

- **WHEN** payload and metadata together exceed `max_message_bytes`
- **THEN** the run fails with `ResourceLimitExceeded`

## ADDED Requirements

### Requirement: Flow limits have phase ownership

Plan::build_with SHALL accept one Flow Limits. Only compile SHALL bound definition bytes, nodes and edges. The plan SHALL retain only run settings for messages, buffers, pending work, concurrency, steps and completions. Runner::limits SHALL return that run group. Run options SHALL respect the plan ceiling. Decision nodes SHALL retain their own rules compiler limits.

#### Scenario: Graph fits but a run cannot start

- **WHEN** a graph is within compile limits but the pending limit is zero
- **THEN** compilation succeeds and the initial admission fails before component invocation
