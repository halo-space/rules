## MODIFIED Requirements

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL reserve the initial message using its pending slot, depth, message size and buffer bytes, then validate each supplied variable before checking cancellation, the deadline or the step limit. Runner::check SHALL accept `&Message`, `&run::Input`, `&(Vars, Message)` and `(&Vars, &Message)` through `run::View`. It SHALL validate synchronously without cloning, consuming or retaining the input. Runner::check_batch SHALL perform the same check on each borrowed or owned item only when requested, without copying borrowed JSON or retaining individual items after validation.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once

#### Scenario: Invalid message and variables

- **WHEN** both a message and a variable violate admission limits
- **THEN** preflight and execution report the message admission error first

#### Scenario: Reuse after a borrowed check

- **WHEN** a host checks a complete input successfully or receives an error
- **THEN** both the original variables and message remain available to inspect or move
- **AND** a later run validates the values it actually receives without relying on prior preflight

#### Scenario: Identical admission priorities

- **WHEN** the same input violates several limits
- **THEN** single and batch preflight return identical errors with the entry node and step one
- **AND** pending capacity, payload depth, metadata depth, message bytes, buffer bytes, variable depths and variable bytes take precedence in that order
- **AND** neither preflight starts a component or processes control options

#### Scenario: Borrowing unchecked input

- **WHEN** a host checks an input containing a variable with 20,000 nested arrays
- **THEN** admission rejects the variable depth without copying the tree and the host can safely drop the original Vars

#### Scenario: Batch preflight borrows unchecked input

- **WHEN** a borrowed message, metadata value or variable contains 20,000 nested containers
- **THEN** the same first limit, entry node and step as single preflight are reported
- **AND** the owner can inspect or safely drop the original and later items remain checkable
