## ADDED Requirements

### Requirement: Borrowed match batches

Observed execution SHALL offer read-only batches after complete matching and
after successful policy selection, without materializing extra owned bindings
or changing previous observer notifications, engine limits or decisions.

#### Scenario: A policy discards a binding

- **WHEN** an observer requests both batches
- **THEN** it can distinguish rule IDs and named input positions before policy selection from the ordered selected bindings before actions
- **AND** the existing per-hit notifications still describe only selected hits

#### Scenario: Execution fails

- **WHEN** a policy conflict prevents selection
- **THEN** matching is observable and no selection batch is produced
- **AND** a later action failure keeps both batches and only completed action notifications
