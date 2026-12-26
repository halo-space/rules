## MODIFIED Requirements

### Requirement: One Flow input per invocation

Runner SHALL accept a Message or (Vars, Message) through run::Input for run, run_with, explain, batch and check_batch. Only run SHALL default single-run controls. The other execution methods SHALL accept Options separately. The API SHALL remove run_with_options and batch_with. Message-only inputs SHALL have empty variables. Admission SHALL check only the message size and the pending slot and buffer bytes required for the initial message.

#### Scenario: Shared controls with separate inputs

- **WHEN** messages with distinct variables execute in the same batch
- **THEN** they keep item order, observer indexes and variable isolation without copying variables to message metadata

#### Scenario: Invalid batch width

- **WHEN** a requested width exceeds the plan ceiling
- **THEN** validation fails before converting or advancing the input iterator and reports the configuration error once
