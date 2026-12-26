## ADDED Requirements

### Requirement: Measure work after parallel staging overflow

Staging measurements SHALL isolate prebuilt component replies from the cost
of constructing their values and distinguish a single large emission from
multiple returning peers. They SHALL verify exact diagnostics and settlement.

#### Scenario: Mixed overflow samples

- **WHEN** a staging optimization is measured
- **THEN** the report includes early overflow, an exact fit, cached and fresh data and a late rejection
- **AND** it distinguishes necessary diagnostic work from avoidable work
