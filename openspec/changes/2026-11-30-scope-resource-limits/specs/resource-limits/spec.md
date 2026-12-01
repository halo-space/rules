## ADDED Requirements

### Requirement: scope declaration counts are bounded

The compiler MUST reject a RuleSet whose payload declaration count exceeds
`Limits.max_payloads` and MUST reject a rule whose var count exceeds
`Limits.max_vars`.

The configured scope limits MUST participate in compiled-plan cache identity.

#### Scenario: too many payloads

- **GIVEN** a RuleSet with more payload declarations than the configured limit
- **WHEN** it is compiled
- **THEN** compilation fails with a resource limit error

#### Scenario: too many vars

- **GIVEN** a rule with more vars than the configured limit
- **WHEN** it is compiled
- **THEN** compilation fails with a resource limit error
