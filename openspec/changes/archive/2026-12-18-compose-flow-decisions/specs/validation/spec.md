## ADDED Requirements

### Requirement: Normalized structured inputs

Owned JSON definitions SHALL preserve array order, sort object keys recursively and respect the text decoder's default container nesting limit. Text definitions SHALL still reject duplicate decoded keys. Callers SHALL be informed that duplicates cannot be recovered from an existing value.

#### Scenario: Key order with preserve_order enabled

- **WHEN** equivalent rule and flow values have different object key order
- **THEN** their results and first validation errors agree with compact text input
