# Change: Add lazy batch admission

## Why

Single-item `check` can reject inputs before execution, while batch APIs must
remain lazy and preserve per-item errors. Hosts that want to validate a batch
before scheduling currently have to write their own loop and may accidentally
collect or execute the whole input.

## What changes

- Add `Engine::check_batch`, a lazy iterator of per-item admission results.
- Add `Runner::check_batch`, a lazy stream of per-message admission results.
- Reuse the existing single-item checks without calling rules or components.
- Keep `Engine::batch` and `Runner::batch` lazy, ordered and independently
  failing per item.

## Non-goals

- No eager validation of the complete input iterator.
- No batch-wide transaction or all-or-nothing error behavior.
- No component calls, rule matching, route inspection or host I/O during
  admission.
