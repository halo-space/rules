## ADDED Requirements

### Requirement: List argument measurement

A host-side benchmark SHALL measure complete list calls with input creation
outside the measurement and separate timing and allocation runs.

#### Scenario: Compare builtin costs

- **WHEN** measuring list.length and list.contains on matching inputs before and after an optimization
- **THEN** include first hits, last hits, misses and a membership operator control
- **AND** report allocation calls, peak live byte increases and latency under default and high-precision ordered JSON
