## MODIFIED Requirements

### Requirement: engine executes compiled rules against facts

The Engine SHALL execute an immutable compiled Plan against caller-provided
Facts and SHALL return a business-facing `Decision` containing the rule-set
identity, resulting Facts, matched rules, emitted events, updated Fact paths,
and host invocations.

#### Scenario: rules match input facts

- **WHEN** an application calls `Engine::execute` with valid Facts
- **THEN** it returns a `Decision`
- **AND** the Decision preserves the existing serialized field names and values

#### Scenario: one-shot evaluation runs

- **WHEN** an application calls `evaluate` or `evaluate_with_limits`
- **THEN** it returns the same `Decision` that an equivalent Engine execution returns
