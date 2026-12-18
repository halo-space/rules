## ADDED Requirements

### Requirement: Weighted plan admission

The cache SHALL bound total estimated bytes and entry count atomically. Each estimate SHALL include compact definition bytes and prepared value bytes. Admission SHALL evict in LRU order until both bounds fit.

#### Scenario: Oversized entry

- **WHEN** one plan exceeds the byte limit
- **THEN** the engine remains usable without inserting the plan or evicting other entries

#### Scenario: Concurrent insertion

- **WHEN** concurrent callers insert or reuse equivalent entries
- **THEN** each retained key is charged once and neither bound is exceeded
