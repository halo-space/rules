## ADDED Requirements

### Requirement: Borrowed compiler names

Conditions, variables, assignment expressions and templates SHALL resolve names against shared immutable payload declarations and local scopes without copying the payload set per rule, pattern or action.

#### Scenario: Temporarily visible binding

- **WHEN** a variable depends on an exists or not binding
- **THEN** its use in that binding's condition is allowed and a later invalid reference reports the original source location
