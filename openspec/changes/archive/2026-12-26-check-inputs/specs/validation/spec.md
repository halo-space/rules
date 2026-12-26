## ADDED Requirements

### Requirement: Reproducible hostile input coverage

The project SHALL exercise malformed JSON, escaped duplicate keys, mixed
container depths, large numbers and resource limits with deterministic offline
inputs. The suite SHALL check successful neighbors, error codes and known
source locations and SHALL fail on unexpected panics.

#### Scenario: Invalid input across compiler paths

- **WHEN** the same invalid definition is validated, compiled and submitted with a cache
- **THEN** the first diagnostic agrees and no failed plan enters the cache

#### Scenario: Decimal outside the evaluator range

- **WHEN** an expression contains a decimal literal without a finite floating point representation
- **THEN** compilation fails with ExpressionParse at the expression path even when arbitrary precision JSON is enabled
- **AND** raw JSON values retain the host's number representation
