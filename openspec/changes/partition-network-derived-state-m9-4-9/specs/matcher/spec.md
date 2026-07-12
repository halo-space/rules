## ADDED Requirements

### Requirement: quantified earlier-candidate retract preserves canonical order

Affected-path recomputation SHALL preserve scan semantics when retract removes a
candidate earlier than the current quantified witness or strict error.

#### Scenario: earlier candidate is retracted

- **WHEN** retract removes a quantified candidate before the current witness or error
- **THEN** remaining candidates are considered in canonical insertion order
- **AND** the Network snapshot or error equals scan recomputation
