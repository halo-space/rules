## ADDED Requirements

### Requirement: concise rule scope names

Rule IR MUST use `payloads` for RuleSet-level shared values and `vars` for
Rule-level variables. The compiler MUST reject the former `globals` and
`localParams` field names as unknown fields.

#### Scenario: payloads and vars compile

- **GIVEN** a RuleSet with `payloads` and a rule with `vars`
- **WHEN** the RuleSet is compiled and executed
- **THEN** both scopes are available according to their declared visibility

#### Scenario: old scope names are rejected

- **GIVEN** a RuleSet containing `globals` or `localParams`
- **WHEN** it is compiled
- **THEN** compilation fails with an invalid schema error
