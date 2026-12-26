## ADDED Requirements

### Requirement: Bounded storage for sibling bindings

A group of sibling matches SHALL share the existing prefix without copying
its full set of names and handles per child. Releasing a long prefix SHALL
use bounded call stack space including on failure.

#### Scenario: A wide prefix followed by a large fan-out

- **WHEN** 64 names precede a stage matching 1,024 candidates under first policy
- **THEN** the matcher keeps the prefix once and a constant amount of row storage per sibling
- **AND** a host benchmark compares execution allocations and latency with narrow and all-policy controls
