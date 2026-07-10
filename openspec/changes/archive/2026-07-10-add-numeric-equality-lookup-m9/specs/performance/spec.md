# Spec: Numeric Equality Lookup Benchmarks M9.3.3

## MODIFIED Requirements

### Requirement: benchmarks compare indexed and fallback Joins

The benchmark suite SHALL include equivalent multi-fact equality joins for
supported string lookup, supported numeric lookup, and a deliberately
ineligible numeric fallback using the same numeric fixtures.

#### Scenario: supported string keys

- GIVEN string user and order identifiers
- WHEN the indexed-string Join benchmark executes
- THEN the M9.3 Beta lookup path is eligible

#### Scenario: supported numeric keys

- GIVEN numeric user and order business keys
- AND the direct-path equality is the first ordered predicate
- WHEN the indexed-number Join benchmark executes
- THEN the M9.3.3 numeric lookup path is eligible

#### Scenario: deliberately ineligible numeric lookup

- GIVEN the same numeric fixtures and residual condition as indexed-number
- AND a harmless Alpha predicate appears before the equality Join
- WHEN the fallback-number benchmark executes
- THEN current lookup extraction is ineligible
- AND matcher uses ordered candidate scanning with the same business Hits
