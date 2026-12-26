## ADDED Requirements

### Requirement: Rejected hit memory follows binding count rather than repeated ID size

Host measurements SHALL isolate the execution of a compiled rule binding
one prebuilt fact repeatedly. They SHALL distinguish extra live allocation
peak from process memory and measure latency separately.

#### Scenario: Reject an oversized selected record

- **WHEN** a large ID is bound once and under many distinct names at a fixed small decision budget
- **THEN** rejected output retains only binding metadata and diagnostics, without an owned copy of the ID per binding
- **AND** a successful control still returns all ordered bindings
