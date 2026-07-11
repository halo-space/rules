# Spec: Composite Equality Lookup Benchmarks M9.3.4

## MODIFIED Requirements

### Requirement: benchmarks compare indexed and fallback Joins

The benchmark suite SHALL include supported string lookup, supported numeric
lookup, deliberately ineligible numeric fallback, and comparable composite
versus single-component equality lookup scenarios.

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

#### Scenario: composite versus single-component lookup

- GIVEN identical multi-tenant facts and expected Hits
- WHEN indexed-composite and indexed-single-component benchmarks execute
- THEN the composite case indexes both tenant and user key
- AND the single-component case indexes tenant only before evaluating residual
  predicates
