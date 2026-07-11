# Spec: Ordered Witness Network Limits M9.4.4

## ADDED Requirements

### Requirement: quantified candidate accounting short-circuits

Canonical candidate-visit accounting SHALL stop at the first quantified witness
or strict error and SHALL NOT charge suppressed later candidates.

#### Scenario: exists witness precedes an error candidate

- GIVEN an exists Pattern whose first candidate matches
- AND a later candidate would error
- WHEN the candidate snapshot is settled with a tight visit budget
- THEN only work through the witness consumes candidate visits
- AND the later candidate neither consumes budget nor reports its error

### Requirement: quantified output uses existing binding limits

Exists and not SHALL retain or remove incoming prefixes without multiplying
them, and every retained prefix SHALL remain subject to max_bindings.

#### Scenario: many incoming prefixes pass exists

- GIVEN an Alpha-only exists witness applies to multiple incoming prefixes
- WHEN the prefixes are retained
- THEN their order and count remain unchanged
- AND no prefix beyond max_bindings is materialized
