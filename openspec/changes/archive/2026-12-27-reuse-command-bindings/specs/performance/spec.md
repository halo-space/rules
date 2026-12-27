## ADDED Requirements

### Requirement: Reuse selected identities within a hit

Command construction SHALL resolve and order output binding identities
only once per selected hit, including when many commands are emitted.
A hit without commands SHALL NOT require an extra command identity cache.
Each command SHALL retain independent owned output and the same compact
JSON field and binding order after admission.

#### Scenario: Multiple commands around an assignment

- **WHEN** two commands of one hit read the same field before and after assignment
- **THEN** their identities match the admitted hit and their arguments reflect each action's current data
- **AND** another hit of the same rule uses its own admitted identities

#### Scenario: Resource limits

- **WHEN** a subsequent command is rejected by a count or byte limit
- **THEN** count admission still precedes the envelope check and an oversized envelope skips all argument calls
- **AND** charging preserves the first excessive JSON write, rule and action path without cloning rejected bindings

#### Scenario: Measurement controls

- **WHEN** evaluating this optimization
- **THEN** measurements separate identity preparation from complete execution across binding widths and zero, one and multiple commands
- **AND** complete execution includes allocation and latency controls with and without argument reads
