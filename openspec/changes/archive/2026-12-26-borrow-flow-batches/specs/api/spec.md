## ADDED Requirements

### Requirement: Flow batch preflight accepts borrowed inputs

`Runner::check_batch` SHALL accept `&Message`, `&run::Input`, `&(Vars, Message)`,
`(&Vars, &Message)` and `run::View` as items through `run::Check`. It SHALL
preserve every owned `Into<run::Input>` conversion. Execution SHALL continue
to require owned inputs.

#### Scenario: Inspect a collection then execute it

- **WHEN** a host checks a borrowed collection of messages or complete inputs
- **THEN** neither successful nor failing checks clone or consume their JSON
- **AND** the host can move the original collection into execution after the stream is dropped

#### Scenario: Stop at the first error or continue

- **WHEN** a stream yields a rejected item
- **THEN** the next item is checked independently only on request
- **AND** dropping the stream performs no additional pulls or conversions

#### Scenario: Lazy owned conversions

- **WHEN** a host provides a custom conversion into `run::Input`
- **THEN** each requested item is converted once and checked through the same entry path
