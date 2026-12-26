## ADDED Requirements

### Requirement: Batch admission is lazy and per item

The rules crate SHALL expose `Engine::check_batch` as a lazy iterator of
`Result<(), Error>`. The Flow crate SHALL expose `Runner::check_batch` as a lazy
stream of per-message admission results. Each result SHALL use the existing
single-item check and SHALL be produced without rule matching, component calls
or side effects. The APIs SHALL not pull inputs that the consumer does not
request.

#### Scenario: The consumer stops early

- **WHEN** a caller requests only the first result from a batch admission API
- **THEN** later inputs are not pulled and no later admission check runs

#### Scenario: One item is invalid

- **WHEN** a batch contains valid and invalid items
- **THEN** each requested item returns its own admission result and the caller
  controls whether iteration stops or continues

### Requirement: Execution batches retain lazy independent semantics

`Engine::batch` and `Runner::batch` SHALL continue to pull inputs lazily,
preserve input order, apply bounded Flow windows and return independent item
errors. Adding admission APIs SHALL not cause execution batches to pre-consume
the complete input or change component invocation order.

#### Scenario: Batch execution is dropped

- **WHEN** a caller drops an execution iterator or stream before exhaustion
- **THEN** unrequested inputs are not pulled and unfinished Flow work is
  dropped according to the existing bounded-window behavior
