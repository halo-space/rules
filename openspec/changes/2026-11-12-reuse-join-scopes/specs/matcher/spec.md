## MODIFIED Requirements

### Requirement: Join matching preserves scan semantics while reusing scope

The matcher SHALL reuse the previous binding scope while scanning candidate
Facts, while preserving candidate order, predicate order, short-circuiting,
strict expression errors, cardinality, and candidate-visit accounting.

#### Scenario: fallback Join keeps strict error precedence

- GIVEN a mixed Join condition with an invalid candidate after a false
  candidate
- WHEN the matcher evaluates the candidates
- THEN it reports the same strict error and ordering as the scan oracle

#### Scenario: quantified matching cleans the current binding

- GIVEN an `exists` or `not` pattern with multiple candidates
- WHEN candidates are evaluated for one incoming binding
- THEN each candidate sees only its own current binding
- AND later incoming bindings do not observe a previous candidate
