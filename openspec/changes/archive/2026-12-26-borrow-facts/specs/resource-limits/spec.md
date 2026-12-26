## ADDED Requirements

### Requirement: Borrowed admission preserves validation priority and ownership

Borrowed preflight SHALL reuse the owned slice validator with identical first
errors, paths and limit locations. It SHALL leave the original values and their
destruction to the owner, even on rejection. Rejected owned inputs SHALL still
be released safely, including unchecked siblings.

#### Scenario: Multiple faults compete

- **WHEN** a group contains both an invalid identity and a value over budget
- **THEN** count is checked first, identities and shapes precede byte accounting, and borrowed and owned checks agree with execution

#### Scenario: A borrowed input exceeds depth

- **WHEN** a borrowed data object exceeds the structural depth ceiling
- **THEN** preflight reports the indexed data path and fact depth limit without cloning or dropping the object
- **AND** a later owned rejection safely releases the same input
