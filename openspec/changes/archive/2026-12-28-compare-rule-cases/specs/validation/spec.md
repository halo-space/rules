## ADDED Requirements

### Requirement: Frozen rule comparisons

The host runner SHALL compare two rule definitions against the same ordered
facts and fixed function responses without delivering side effects. It SHALL
compile each version once and run each compiled plan once per input.

#### Scenario: Different decisions

- **WHEN** rules change matching, policy selection, cross-kind action order, rendered output or final facts
- **THEN** the named case identifies additions, removals and changes with paths and bounded previews
- **AND** identical behavior with different version labels alone is unchanged

#### Scenario: Different failures

- **WHEN** either version fails compilation or execution
- **THEN** the report distinguishes failures by stage and structured diagnostics, keeps comparable completed observations and never invents a partial decision
- **AND** the runner continues with remaining inputs and distinguishes differences from tool errors
