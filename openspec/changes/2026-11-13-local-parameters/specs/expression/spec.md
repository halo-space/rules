## ADDED Requirements

### Requirement: rule vars are compiled and scoped

The compiler MUST accept ordered `vars` declarations and make their
values available to Pattern and Action expressions within the declaring rule.
Vars MUST be read-only and evaluated in declaration order.

#### Scenario: var is used by a Pattern

- **GIVEN** a rule var references the current Fact binding
- **WHEN** the Pattern evaluates
- **THEN** the expression sees the current Fact and the condition can match

#### Scenario: var is used by an Action

- **GIVEN** a selected Hit and a var based on its bindings
- **WHEN** an Action evaluates its value or template
- **THEN** the Action sees the computed var value

#### Scenario: var names are invalid or duplicated

- **GIVEN** an empty, invalid, duplicated, or conflicting var name
- **WHEN** the RuleSet is compiled
- **THEN** compilation fails with a schema or reference error
