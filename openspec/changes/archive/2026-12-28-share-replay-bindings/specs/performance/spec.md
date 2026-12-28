## ADDED Requirements

### Requirement: Wide replay measurement

Host measurements SHALL compare narrow and wide binding replays using identical inputs, policy and hit counts across runner versions.

#### Scenario: Many matches share a prefix

- **WHEN** the host compares the same versions under first with many raw hits and one selection
- **THEN** the benchmark records per-process peak RSS and elapsed time, checks output and exit status and includes the logical binding limit
- **AND** it identifies measurement scope without imposing a machine-specific speed or memory threshold
