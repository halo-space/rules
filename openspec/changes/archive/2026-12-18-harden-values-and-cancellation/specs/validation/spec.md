## ADDED Requirements

### Requirement: Feature-independent JSON definitions

The JSON decoder SHALL retain numeric types and reject duplicate decoded keys under serde_json default, preserve_order, arbitrary_precision and combined features. Compilers SHALL process definition object keys in deterministic sorted order.

#### Scenario: Decimal input

- **WHEN** a consumer enables arbitrary_precision
- **THEN** standalone and nested decimals remain JSON numbers

#### Scenario: Reordered template

- **WHEN** a consumer enables preserve_order and loads equivalent definitions in different object orders
- **THEN** cached and direct compilation produce identical decisions and first errors
