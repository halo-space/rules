## ADDED Requirements

### Requirement: Rule text satisfies both byte limits

The compiler SHALL check the source length before parsing and charge compact
JSON against the same rule byte limit before consulting the cache or
evaluating static payloads. Owned definitions SHALL use the compact limit.

#### Scenario: A short numeric token expands

- **WHEN** the raw document fits but its decoded compact encoding exceeds the budget
- **THEN** validation, direct compilation and cached compilation all fail at the rule byte limit

### Requirement: Flow admission covers the initial buffer

Runner checks and execution SHALL use the same pending count, message size
and buffer reservation for a single entry message.

#### Scenario: Buffer smaller than the initial message

- **WHEN** the individual message fits but the buffer cannot hold its compact bytes
- **THEN** preflight and execution reject the same entry node at step one before calling any component
