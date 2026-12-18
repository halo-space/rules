## ADDED Requirements

### Requirement: Phase-local evaluation accounting

All expression scopes SHALL borrow a budget with the phase's value bounds and cumulative call accounting. Compilation and each execution SHALL own independent counters. Arrays, function arguments and callback results SHALL use the same checks in both phases while retaining their own limits.

#### Scenario: Lazy evaluation across repeated runs

- **WHEN** a prepared value and a runtime variable each need the entire call budget in their own phase
- **THEN** repeated reads in one scope and skipped branches do not call the host again and the next execution starts with a fresh budget
