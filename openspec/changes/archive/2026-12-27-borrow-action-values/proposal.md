# Borrow action values until admission

## Why

An oversized assignment currently copies its value into a result and a live
fact before the update can be refused. A whole template expression also
materializes borrowed data before checking its field budget.

## What Changes

- Measure accepted actions separately from staged and final-size failures.
- Preserve evaluated operands through destination checks and staged charging.
- Materialize the admitted values required by facts, updates and templates.

## Impact

This affects internal evaluation and action output. No public API, wire shape,
budget definition, callback contract or new configuration is needed.
