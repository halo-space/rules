## ADDED Requirements

### Requirement: Reproducible join key measurements

The host benchmark SHALL report relative live allocation peaks, allocation
counts, visits and hits for repeated and distinct wide numeric join keys.

#### Scenario: Width changes

- **WHEN** a host compares an equality to a wider set of duplicate or independent components
- **THEN** it measures execution after preparing the input and engine and checks visits and matches
