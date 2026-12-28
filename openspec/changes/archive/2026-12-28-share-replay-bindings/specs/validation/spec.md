## ADDED Requirements

### Requirement: Compact replay identity

The host comparison runner SHALL reuse rule binding names and shared prefixes of input indices without changing the identity of any match, the callback sequence or the number of rule executions.

#### Scenario: Equivalent layouts and changing input indices

- **WHEN** the same rule ID and binding name to input index mapping occur with different declaration orders, iterator orders or storage layouts
- **THEN** the comparison treats them as the same identity, serializes bindings in ascending name order and aligns equal occurrences in observation order
- **AND** a changed name or input index remains detectable even when the prefix is shared
- **AND** each compiled side executes once per input, preserving selection and completed action order

#### Scenario: Independent logical budgets

- **WHEN** matching or selection captures shared rows on either side of a comparison
- **THEN** each batch accepts exactly 1,000,000 logical entries and counts every repeated prefix in full
- **AND** the next entry fails that comparison with the case and side, exit status 2 and no partial report
