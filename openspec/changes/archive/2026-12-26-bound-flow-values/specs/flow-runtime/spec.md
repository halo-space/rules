## MODIFIED Requirements

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL check only the message depth, message size and the pending slot and buffer bytes required for the initial message.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once

## ADDED Requirements

### Requirement: Flow message depth

Flow SHALL check the payload and each metadata value independently before
measuring serialized bytes. Each array and object counts as one level, even
when empty. Scalars count as zero. The Message envelope and metadata key map
do not count. The ceiling SHALL be 127. The first excessive container SHALL
produce ResourceLimitExceeded at 128 for message depth or metadata depth.
The same check SHALL apply to preflight, execution, concurrent staging,
completion, routing before fan-out and the assembled join.

#### Scenario: Entry rejected

- **WHEN** the payload or a metadata value has 128 nested containers
- **THEN** preflight and execution report the entry node and step one without invoking a component

#### Scenario: Deep emission

- **WHEN** a component emits an over-depth message to multiple targets
- **THEN** the limit failure identifies the producer and step before any fan-out clone

#### Scenario: Join adds a container

- **WHEN** a join combines inputs with a deepest payload of 127 levels
- **THEN** its new array fails at the receiving node with the triggering input and step
- **AND** combining payloads of 126 levels with equal metadata values of 127 levels passes the depth check

### Requirement: Safe disposal of unchecked messages

Message SHALL preserve values until ownership is transferred or the message
is dropped. Dropping it SHALL bound call stack use independently of untrusted
depth, including messages never measured. Borrowed checks SHALL leave the
original message intact. Extraction SHALL transfer both raw parts to the host.

#### Scenario: Earlier failure or cancellation

- **WHEN** a route error or cancellation discards an outcome containing very deep messages
- **THEN** the earlier error is preserved and all remaining messages are safely released

#### Scenario: Abandoned work

- **WHEN** a future or batch owning deep messages is dropped before processing all inputs
- **THEN** those messages are safely released without forcing further input or component calls
