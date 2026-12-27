## ADDED Requirements

### Requirement: Shared observer identities

The built-in collector SHALL use owned Arc<str> rule IDs for hit and action
events and SHALL share the compiled ID across all events for that rule.
Engine dispatch SHALL use observer::Rule carrying the borrowed shared ID.
Observer::on_rule SHALL forward by default to exactly one existing on_hit or
on_action callback, without allocating an owned event for custom observers.
The collector SHALL preserve borrowed Observer callbacks, the event slice, notification
order, action indices, and the original success or failure. Decision records
and their JSON representation SHALL remain unchanged.

#### Scenario: Many selected hits before rejection

- **WHEN** many hits of a single rule are selected before its first decision record fails the byte limit
- **THEN** each selected hit is recorded in order with one shared ID and a single terminal error follows

#### Scenario: Repeated actions and collector reuse

- **WHEN** multiple rules complete actions and the collector is reused
- **THEN** each action records its current rule and index, all notifications of the same compiled rule share storage, and prior events are unchanged
- **AND** a cloned event remains readable after dropping the engine and collector
