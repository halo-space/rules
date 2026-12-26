## MODIFIED Requirements

### Requirement: vars respect expression demand

Expressions SHALL resolve only accessed variables, including dependent vars and presence calls. Results SHALL be local to the current candidate or action.

#### Scenario: skipped division

- **WHEN** a false guard precedes a reference to a variable that would divide by zero
- **THEN** evaluation short-circuits without evaluating that variable
- **AND** ordered scan and indexed lookup agree
