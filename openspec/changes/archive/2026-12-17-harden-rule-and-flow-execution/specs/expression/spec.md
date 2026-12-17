## ADDED Requirements

### Requirement: Fact key access and presence agree

Quoted Fact keys SHALL use field semantics for reads and presence checks, including envelope fields. Safe indexing SHALL accept both `?[0]` and `?.[0]`.

#### Scenario: present nullable keys

- **WHEN** a Fact has a quoted business key with an explicit null
- **THEN** exists and is_null are true and is_missing is false

### Requirement: vars respect expression demand

Expressions SHALL resolve only accessed variables, including dependent vars and presence calls. Results SHALL be local to the current candidate or action.

#### Scenario: skipped division

- **WHEN** a false guard precedes a reference to a variable that would divide by zero
- **THEN** evaluation short-circuits without evaluating that variable
- **AND** scan, indexed lookup and incremental matching agree
