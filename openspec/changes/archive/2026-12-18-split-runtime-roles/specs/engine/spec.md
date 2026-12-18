## ADDED Requirements

### Requirement: Single execution lifecycle

Input conversion and validation SHALL precede observation. After start the engine SHALL publish selected hits before any actions, report only completed actions and send exactly one terminal notification after success or failure. Explaining and ordinary execution SHALL preserve error order.

#### Scenario: Failure after an action

- **WHEN** a later action or final decision validation fails
- **THEN** prior completed actions are observed, the original error is reported once and completion is omitted
