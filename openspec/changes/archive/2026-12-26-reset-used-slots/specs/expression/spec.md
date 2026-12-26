## ADDED Requirements

### Requirement: Candidate switches release initialized variable results

A scope SHALL discard every initialized variable result before evaluating a
different candidate. It SHALL keep the original lazy evaluation order, first
error, budget charges and host function calls. Aliases SHALL share a single
source result only within the current scope and candidate.

#### Scenario: Read sets change between candidates

- **WHEN** a candidate reads a dependent variable and its alias, the next skips them and a later candidate reads them again
- **THEN** the later read evaluates against the current facts and prefix
- **AND** the skipped expressions perform no work or budget charges

#### Scenario: Evaluation stops on a failure

- **WHEN** a variable fails after another variable has been evaluated
- **THEN** the first failing declaration, calls and budget location are preserved
- **AND** the next execution has no cached result from the failed one

#### Scenario: A match short-circuits

- **WHEN** an exists or not pattern reaches a witness
- **THEN** later candidates remain unevaluated and a new prefix or action starts with independent variable results
