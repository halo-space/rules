## ADDED Requirements

### Requirement: Flow variable byte budget

Flow `limits::Run.max_vars_bytes` SHALL default to 1,048,576 bytes per input.
An empty Vars map SHALL cost zero. A nonempty map SHALL cost its compact JSON
UTF-8 bytes, including escaped keys, delimiters and values, excluding the
outer `variables` field and envelope. Measurement SHALL use checked arithmetic,
stop on excess and avoid materializing the complete encoding. The runtime
SHALL charge the map once per admission, independently of message, staging
and buffer budgets. Hosts remain responsible for pre-construction limits,
allocation overhead, concurrency across runs and total process memory.

#### Scenario: Exact fit on a branching run

- **WHEN** the encoded map fits exactly and the message also fits its own limits
- **THEN** nodes on every branch can borrow the same variables without further byte charges

#### Scenario: No variables allowed

- **WHEN** the limit is zero
- **THEN** a message alone or with an empty map passes the variable check
- **AND** even one key with a null value exceeds the limit
