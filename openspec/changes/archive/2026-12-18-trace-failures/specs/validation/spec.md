## ADDED Requirements

### Requirement: Nested template diagnostics

Event payload and invoke argument errors SHALL retain the input rule, action, field, nested object keys and array positions in compilation and rendering. Quoted keys SHALL be unambiguous. Budget names and more specific variable locations SHALL be preserved.

#### Scenario: Nested expression fails

- **WHEN** a template expression at detail[0].price fails in the first rule and first event action
- **THEN** the source is rules[0].then[0].payload.detail[0].price with the original phase and code

#### Scenario: Expression compilation exceeds a budget

- **WHEN** expression bytes, tokens, parser depth or AST limits are exceeded
- **THEN** the structured limit location preserves the budget name and the input path independently identifies the affected expression
