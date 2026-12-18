## ADDED Requirements

### Requirement: Exact integer literals

The compiler SHALL reject integer literals outside the interval from i64::MIN to u64::MAX before rounding. Division SHALL retain its floating result.

#### Scenario: Large neighbors

- **WHEN** adjacent integer literals exceed u64::MAX
- **THEN** compilation fails instead of producing an equality match

#### Scenario: Representable neighbors

- **WHEN** two distinct integers above 2^53 are representable
- **THEN** equality distinguishes them
