# Release facts independently of admission

## Why

Rejecting one input protects the facts already admitted for checking. A borrowed
fact or the unread tail of a batch can still abort the process on ordinary drop.
In a 2 MiB thread, a 20,000-level value reproduced this after a borrowed check
and after collecting either batch iterator up to the first error.

## What Changes

- Make automatic cleanup a responsibility of `Fact`, including unvalidated values.
- Leave admission order and lazy consumption unchanged.
- **BREAKING** Rust callers moving fields out of `Fact` must use `into_parts`
  or take individual fields by mutable reference. The JSON shape is unchanged.

## Impact

Affects rules input ownership and consumers that move fields. No new limit,
Flow behavior, or change to the rules schema.
