## MODIFIED Requirements

### Requirement: assignment paths are strict

An assignment SHALL reject a missing or non-object intermediate path segment.
The final field MAY be newly created.

#### Scenario: missing intermediate path fails

- GIVEN a Fact whose data has no `risk` object
- WHEN an action assigns `order.risk.level`
- THEN execution returns `ActionTargetNotFound`
- AND the Fact is not modified
