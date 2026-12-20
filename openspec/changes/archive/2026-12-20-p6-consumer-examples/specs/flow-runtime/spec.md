## ADDED Requirements

### Requirement: Business examples preserve host boundaries

Each business example SHALL show framework execution and leave persistence, external I/O, retries, embedding, object storage and message delivery to host code.

#### Scenario: Decision output reaches a host boundary

- **WHEN** an example evaluates a business input
- **THEN** it prints or returns facts, events, commands, routes or metadata that the host can consume
- **AND** the framework does not perform the external side effect
