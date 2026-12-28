## ADDED Requirements

### Requirement: Fixed route memory comparison

Host benchmarks SHALL measure Flow construction and registered preview using a repeatable graph with many nodes, a shared handler and individually wired edges.

#### Scenario: Increasing declaration width

- **WHEN** comparing narrow and wide handlers on the same graph
- **THEN** measurements distinguish retained heap bytes, peak heap bytes and allocation calls for plan and preview
- **AND** reports disclose preparation, result lifetime and the cost of any shared lookup, with no absolute CI performance threshold
