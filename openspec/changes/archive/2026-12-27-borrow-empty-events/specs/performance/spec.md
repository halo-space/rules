## ADDED Requirements

### Requirement: Empty event construction uses a single staged charge

An event with omitted payload or an empty payload object SHALL use the same empty object output. After checking the event quota it SHALL commit without building an action scope or previewing a second copy of the record. Every event SHALL borrow its rule ID and name until the complete record passes the staged byte check. These changes SHALL preserve the independent final decision check and original error paths, observer callbacks and event order.

#### Scenario: A selected rule emits consecutive empty events

- **WHEN** a rule interleaves omitted payloads, empty objects and rendered actions
- **THEN** each event keeps its own ordered output and successful action notification
- **AND** populated templates still read current facts and preview their envelope before field evaluation

#### Scenario: Count and byte limits compete

- **WHEN** a full event quota and insufficient bytes would both reject the next event
- **THEN** the quota error wins and no action notification is emitted for that event
- **AND** with quota available the first excessive compact write reports the original byte error and action index

#### Scenario: Final framing exceeds the decision budget

- **WHEN** every action fits but the final decision exceeds the byte limit
- **THEN** all successful action notifications precede one terminal error and no partial decision is returned

#### Scenario: A maintainer compares empty event costs

- **WHEN** measuring complete executions with varied binding widths, event counts and name lengths
- **THEN** the host SHALL measure allocations and peak extra live bytes separately from latency and include count rejection, byte rejection and populated controls
