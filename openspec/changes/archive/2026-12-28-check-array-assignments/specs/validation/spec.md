## ADDED Requirements

### Requirement: Nested array assignments with declared fields

For rules with applicable host field declarations, the compiler SHALL follow known array item types through nested assignment literals, variable aliases and indexed references. It SHALL inspect the same stored list at most once at each target depth per assignment.

#### Scenario: Known incompatible inner type

- **WHEN** a field expects arrays of numbers and a literal or aliased row contains an inferred string item type
- **THEN** compilation rejects the first known incompatible row in declaration order with `InvalidSchema`, the source rule ID and the original `rules[i].then[j].value` path in the compile phase
- **AND** invalid assignment targets and existing validation errors within the source expression still take precedence

#### Scenario: Incomplete evidence

- **WHEN** an array contains an empty row, a row with no common item kind, or an unknown result type
- **THEN** the checker does not assume unknown item types, lengths or host return values
- **AND** it still checks other independently typed rows and any known array dimensions

#### Scenario: No relevant declarations

- **WHEN** the host provides no field declarations for the rule
- **THEN** assignment compilation and execution retain dynamic behavior, including the order and number of host calls
