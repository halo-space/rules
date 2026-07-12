# Spec: Lifecycle Mutation Baselines M9.4.7

## ADDED Requirements

### Requirement: cold and localized mutation baselines are reproducible

The project SHALL provide Criterion scenarios comparing cold scan execution,
cold Network loading, localized Network mutation, and full scan recomputation
with fixture construction outside timed iterations.

#### Scenario: localized update is measured

- GIVEN a settled multi-Fact working set
- WHEN one Fact changes a localized Join
- THEN Criterion measures internal update plus snapshot separately
- AND measures full scan recomputation of the equivalent current Fact set

### Requirement: benchmark-only access is absent from default builds

The project SHALL gate its hidden internal benchmark harness behind a
non-default feature and SHALL NOT expose Network lifecycle methods in ordinary
library builds.

#### Scenario: the crate builds with default features

- GIVEN `internal-bench` is not enabled
- WHEN the library is compiled
- THEN benchmark-only Network access is absent
- AND `Engine::execute` remains the production matching entrypoint
