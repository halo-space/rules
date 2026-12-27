# Avoid redundant work for empty events

## Why

Both omitted and explicitly empty payloads build a binding scope and measure the empty event twice. The current implementation also copies both names before knowing whether the event fits.

## What Changes

- Measure full execution on narrow and wide hits, long names, repeated events, rejection and nonempty controls.
- Treat both empty forms as the same field-free action template. Preserve object validation and dependency inspection for events and commands.
- Borrow the event identity until the complete record fits. Use the existing slot and skip scope construction and envelope preview for empty events.

## Impact

Internal action compilation, template dispatch and output records, host benchmark and regressions. No public API, schema, limit or observer changes.
