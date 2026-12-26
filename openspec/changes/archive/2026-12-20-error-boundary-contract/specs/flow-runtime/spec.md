## ADDED Requirements

### Requirement: Flow errors expose a stable host boundary

Flow execution SHALL expose a stable `error::Code`, node and optional step.
Decision components SHALL expose the original `rules::Error` through the
standard `std::error::Error::source()` chain. Ordinary component errors SHALL
not acquire an invented source.

#### Scenario: A decision failure keeps its rule cause

- **WHEN** a decision component fails while compiling or executing rules
- **THEN** the Flow error has the decision error code and `source()` returns the
  original `rules::Error`

#### Scenario: A component failure has no fabricated cause

- **WHEN** a host component returns a Flow error directly
- **THEN** the error keeps its Flow code and `source()` is empty

### Requirement: Control and batch semantics are explicit

`Cancelled` and `DeadlineExceeded` SHALL terminate the current run without
starting later work. `Runner::batch` SHALL yield independent item results in
input order, including per-item control errors, and SHALL stop pulling after
the stream is dropped.

#### Scenario: Cancellation prevents later work

- **WHEN** a shared cancellation is signalled before a pending component starts
- **THEN** that component and its downstream work are not started and the item
  returns `Cancelled`

#### Scenario: Batch item errors remain independent

- **WHEN** one batch item returns a component error
- **THEN** its result contains that error while other accepted items retain
  their own result positions
