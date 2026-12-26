## ADDED Requirements

### Requirement: Error ownership and code access

Each Error and error::Info SHALL return its crate's copyable error::Code by value. A custom rule input SHALL be able to report its own source path. Only the engine SHALL attach phase and rule identity to a live rule error. Serialization, typed nested causes and separate source and limit paths SHALL be preserved.

#### Scenario: A host rejects invalid input

- **WHEN** an implementation of fact::Input rejects a field with an explicit path
- **THEN** the engine attributes the fact phase, preserves that path and does not assign a rule

#### Scenario: A rule fails inside a Flow node

- **WHEN** a consumer reads both live errors and both snapshots
- **THEN** the outer and nested code values agree with their respective snapshots without borrowing or cloning codes
