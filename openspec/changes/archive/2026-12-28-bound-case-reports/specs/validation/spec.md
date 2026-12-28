## ADDED Requirements

### Requirement: Bounded assertion and comparison reports

The standalone case runner SHALL bound retained report data independently of engine budgets and fixture limits. It SHALL retain only a bounded staging buffer in memory and move large reports into automatically removed temporary storage. The compact UTF-8 `cases` array SHALL be limited to 32 MiB, including brackets, separators, escaped strings, summaries and all retained details.

#### Scenario: A complete report fits

- **WHEN** the encoded cases array fits, including an exact fit, even if the one MiB memory threshold is crossed
- **THEN** the runner emits the same ordered report and exit status as before, including original rule IDs, paths, previews and per-channel truncation indicators
- **AND** the runner does not keep an in-memory history of completed cases or a list of owned strings for every comparison detail

#### Scenario: An array crosses the limit

- **WHEN** the first byte over the allowance occurs in a case
- **THEN** the runner stops retaining further report data, still grades each remaining case once, and counts all failures or changed cases, including later ones
- **AND** it exits 2 with no JSON on stdout and a bounded diagnostic identifying the first crossing case, actual and allowed array bytes, final totals and a way to obtain complete details
- **AND** even a suite with no differences cannot be reported as passed when its report is incomplete

#### Scenario: Temporary storage is unavailable

- **WHEN** temporary storage cannot be created or written while collecting a report
- **THEN** the runner reports a tool failure with the I/O cause, no partial stdout and exit status 2
- **AND** normal small reports do not require a temporary file
