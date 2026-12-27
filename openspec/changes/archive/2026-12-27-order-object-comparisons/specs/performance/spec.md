## ADDED Requirements

### Requirement: Object key ordering borrows input names

The evaluator SHALL keep traversal frames bounded by active nesting depth. It SHALL consume an already sorted key order from either side directly. When neither object supplies that order, it MAY use separate scratch space proportional to the keys of active unordered objects. Ordering SHALL NOT clone names or JSON values or mutate inputs.

#### Scenario: A search compares many unordered objects

- **WHEN** a candidate differs with some field names still pending
- **THEN** the next candidate starts with no pending fields from the previous comparison
- **AND** the same key storage capacity is reusable until the search ends

#### Scenario: Inputs are already ordered

- **WHEN** either object presents its keys in ascending string order or the key sets differ
- **THEN** no key sorting buffer is required
