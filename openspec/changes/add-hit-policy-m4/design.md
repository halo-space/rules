# Design: Hit Policy M4

## Runtime Flow

```text
Engine::execute
  -> matcher
  -> hits
  -> policy
  -> matched output
```

## Hit

A hit records one satisfied rule binding:

```text
rule_id
salience
sequence
binding_sequence
```

## Sort Order

Policy sorts hits by:

1. `salience` descending
2. `sequence` ascending
3. `binding_sequence` ascending

## Hit Policy

- `all`: keep every hit after sorting.
- `first`: keep the first hit after sorting.
- `priority`: keep hits with the highest salience.
- `unique`: allow exactly zero or one hit; otherwise return
  `HitPolicyConflict`.

## Future Work

- Agenda groups.
- Hit groups.
- Action execution after policy selection.
- Stateful conflict resolution.
