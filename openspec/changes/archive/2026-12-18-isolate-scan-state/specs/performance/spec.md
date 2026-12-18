## ADDED Requirements

### Requirement: Comparable runtime cost measurements

The project SHALL record reproducible compilation times with unused declarations, fact slot storage, cache latency and lock waits at varying hit rates and concurrency, and a mixed-duration branch comparison with peak pending output.

#### Scenario: Early admission can expose side effects

- **WHEN** a sliding window can start more work before an earlier failure is known
- **THEN** the runner retains the group admission contract and the comparison documents the difference
