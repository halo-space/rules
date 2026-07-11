# Spec: Capability-Oriented Test Modules M9.4.5

## ADDED Requirements

### Requirement: integration test files are capability-oriented

Integration test filenames SHALL describe the capability under test rather than
an implementation milestone number.

#### Scenario: a matcher test is extended

- GIVEN a test covers Join lookup behavior
- WHEN the test file is selected
- THEN its name identifies Join lookup or matcher behavior
- AND the filename does not require historical milestone knowledge
