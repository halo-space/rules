## ADDED Requirements

### Requirement: Ordered bounded scheduling

The runner SHALL default to serial FIFO. A positive concurrency width limited by max_concurrency SHALL allow concurrent branch calls while assigning steps, committing dispatches and returning completions in FIFO order. An ordered batch SHALL apply the width across independent runs with serial branches inside each run.

#### Scenario: Out-of-order completion

- **WHEN** a later sibling completes first
- **THEN** the output order and logical steps follow input order

#### Scenario: Failed group

- **WHEN** multiple component calls fail
- **THEN** admitted calls settle and the earliest logical failure wins without starting a subsequent group

#### Scenario: Cancellation

- **WHEN** cancellation or deadline expiry is observed
- **THEN** no further component is started and the affected run returns no partial output

#### Scenario: Independent messages

- **WHEN** one item of an ordered batch fails
- **THEN** subsequent items remain individually consumable and results are never reordered

### Requirement: Explicit source joins

A join node SHALL declare all distinct incoming sources exactly once and at least two sources. It SHALL accept a single message from each source, presenting the ordered payload array with common metadata to the component once per run. Ordinary nodes SHALL process each incoming message separately.

#### Scenario: Incomplete or conflicting inputs

- **WHEN** a source repeats, metadata differs or only some sources arrive by the end of a run
- **THEN** the run fails with a join diagnostic identifying the target

#### Scenario: Unused branch

- **WHEN** no source reaches a join
- **THEN** it never runs and does not fail the flow

## MODIFIED Requirements

### Requirement: retained message bytes are bounded

Flow SHALL enforce max_buffer_bytes on the sum of serialized queued, admitted, joining and completed messages including metadata. The runner SHALL charge all targets before cloning and release an admitted input at its turn in FIFO dispatch order. The group staging bound is separate and takes precedence if combined replies exceed it.

#### Scenario: combined messages exceed the limit

- **WHEN** individually valid messages exceed the aggregate budget
- **THEN** the run fails with a contextual resource limit error before retaining those messages

#### Scenario: pending siblings are admitted together

- **WHEN** dispatch of the first result would exceed the budget with later sibling inputs still charged
- **THEN** the runner rejects the dispatch as it would in serial order
