## MODIFIED Requirements

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL reserve the initial message using its pending slot, depth, message size and buffer bytes, then validate each supplied variable before checking cancellation, the deadline or the step limit. Runner::check SHALL check a borrowed message alone. Runner::check_batch SHALL check the complete input only when requested.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once

#### Scenario: Invalid message and variables

- **WHEN** both a message and a variable violate admission limits
- **THEN** preflight and execution report the message admission error first

## ADDED Requirements

### Requirement: Bounded Flow variables

Flow SHALL check each Vars value independently with the same depth ceiling
as message payloads. Arrays and objects, including empty ones, SHALL each
add one level. Scalars, the variables map and the Vars envelope SHALL add
none. Variable values SHALL NOT be charged against message or buffer bytes.

#### Scenario: Variables at the ceiling

- **WHEN** a message fits its own limits and two variables each have 127 nested containers
- **THEN** admission succeeds and the component sees both original values

#### Scenario: Variable too deep

- **WHEN** a variable contains a 128th nested container
- **THEN** batch preflight and execution return ResourceLimitExceeded for variable depth at the entry node and step one
- **AND** no component starts, explanation records no steps and an execution observer receives one terminal error with the original item index when applicable
- **AND** later valid items can run independently

### Requirement: Safe disposal of unchecked variables

Vars SHALL preserve the supplied values and their serialized form. Dropping
Vars SHALL bound call stack use regardless of JSON depth, even when a prior
error, cancellation or early exit bypasses validation.

#### Scenario: Unpolled input

- **WHEN** a caller drops an unpolled run or an unread batch holding Vars with 20,000 nested containers
- **THEN** cleanup completes without polling the input or recursively dropping the deep tree
