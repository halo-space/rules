## ADDED Requirements

### Requirement: Flow output has an independent compact byte limit

Flow SHALL apply `limits::Run::max_output_bytes` independently to every run
or batch item, defaulting to 32 MiB. The limit SHALL include the complete
compact UTF-8 JSON representation of Output, including escaped names,
optional routes, messages, separators, graph ID and final statistics.
Message admission, retained bytes and parallel staging SHALL keep their
existing accounting. Preflight SHALL NOT attempt to predict output size.

#### Scenario: Repeated terminal labels

- **WHEN** a complete or unhandled record would put the accumulated records and separators over the output limit
- **THEN** reject it before copying its node label or appending the completion
- **AND** report ResourceLimitExceeded for output bytes at the dispatch node and step after the usual count, message and buffer checks
- **AND** reuse measured message bytes without serializing message content again

#### Scenario: The outer envelope exceeds the remaining allowance

- **WHEN** the completion sequence fits and there are no incomplete joins
- **THEN** include the actual graph ID, counters and remaining framing exactly once
- **AND** accept equality and reject an excess at the output root without a partial result

#### Scenario: A failed item is followed by a smaller one

- **WHEN** a batch item reaches the output limit and the next item fits
- **THEN** only the offending item fails and the original error reaches its observer once
- **AND** the next item receives the full independent limit

## MODIFIED Requirements

### Requirement: Flow limits have phase ownership

Runner::build_with SHALL accept one Flow Limits. Only compile SHALL bound definition bytes, nodes and edges. The plan SHALL retain only run settings for messages, variables, buffers, output bytes, pending work, concurrency, steps and completions. Runner::limits SHALL return that run group. Run options SHALL respect the plan ceiling. Decision nodes SHALL retain their own rules compiler limits.

#### Scenario: Graph fits but a run cannot start

- **WHEN** a graph is within compile limits but the pending limit is zero
- **THEN** compilation succeeds and the initial admission fails before component invocation
