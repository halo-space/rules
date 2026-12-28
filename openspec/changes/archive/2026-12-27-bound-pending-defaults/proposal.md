# Bound waiting operands by default

## Why

A 1 MiB field can produce dozens of simultaneously live converted strings.
The default single-value, argument and variable budgets do not bound their
sum. Static payload expressions can hold similar values during compilation.

## What Changes

- Enable finite defaults for the existing `max_pending_bytes` in each phase.
- Retain explicit zero, higher finite budgets and `usize::MAX` as opt-out.
- Measure both phases, including the cost on admitted expressions.

## Impact

Definitions or runs previously admitted can fail earlier with
`ResourceLimitExceeded` at the expression waiting for its next operand.
The host still controls aggregate process resources and concurrency.
No new public API, Flow setting or wire field is required.
