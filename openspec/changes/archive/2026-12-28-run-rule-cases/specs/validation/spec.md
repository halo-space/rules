## ADDED Requirements

### Requirement: Host-side rule cases

The independent rule case runner SHALL use public compiler and engine APIs.
It SHALL accept bounded named fixtures, use only explicitly configured pure
stubs for custom functions, and never dispatch events or commands.

#### Scenario: Selected outputs

- **WHEN** cases are provided for the same definition
- **THEN** the runner compiles once and executes each runtime case on independent facts
- **AND** it compares each requested matched, updates, events and commands array in order, including duplicates, bindings and nested JSON values
- **AND** omitted channels are ignored and explicit empty arrays require no output

#### Scenario: Expected failure

- **WHEN** a case expects an error
- **THEN** stage and code must match, together with any specified rule, phase and path
- **AND** compilation cannot satisfy an expected runtime failure or vice versa
- **AND** invalid fixtures or stubs fail setup before any case can pass

#### Scenario: Actionable failures

- **WHEN** an assertion fails
- **THEN** the report identifies the case, responsible rule when available, first difference path and bounded expected and actual previews
- **AND** remaining cases run and the exit status distinguishes mismatches from setup failures
