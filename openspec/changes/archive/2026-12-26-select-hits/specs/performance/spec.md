## ADDED Requirements

### Requirement: Measure selection separately from execution

Policy comparisons SHALL distinguish selection time on complete hit vectors
from execution time and peak allocation. They SHALL cover mixed ranks, partial
ties and equal ranks, and verify selected results or the exact unique conflict.

#### Scenario: A large tied set

- **WHEN** all four policies are measured on the same hit count
- **THEN** the result identifies the rank distribution and the measured window
- **AND** the selection window excludes matching, output construction and test validation
