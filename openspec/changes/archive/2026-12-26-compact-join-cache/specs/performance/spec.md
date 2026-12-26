## ADDED Requirements

### Requirement: Join memory measurements use fixed visits
The host benchmark SHALL measure mixed joins with fixed candidate counts and
vary prefix and predicate counts. It SHALL check visits and hits, exclude input
preparation and compilation, and separate peak allocation from latency.

#### Scenario: Predicate count changes
- GIVEN identical candidates and a fixed number of prefixes with no final matches
- WHEN the host varies the number of passing Alpha predicates before a false Join
- THEN visits and hits stay fixed for that prefix count and the report identifies the workload
