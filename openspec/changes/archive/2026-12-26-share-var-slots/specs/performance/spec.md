## ADDED Requirements

### Requirement: Variable alias storage is independent of chain length

A direct alias chain SHALL NOT clone JSON, allocate an evaluation frame or
reserve another value cell per alias at execution time. Host measurements
SHALL separate allocator instrumentation from latency samples.

#### Scenario: Many names reference one large value

- **WHEN** one source and a chain of direct names expose the same large string or array
- **THEN** the number of runtime result cells and copies for that source stays constant
- **AND** the engine preserves independent costs for arguments, constructed results and outputs
