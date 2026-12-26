# Compact the join cache

## Why

A mixed conjunction currently stores one result per reached Alpha predicate
and fact, even if the stage has only one prefix. Increasing predicate count
can multiply memory at a fixed visit budget.

## What Changes

- Measure the current matcher on fixed inputs before changing it.
- Limit temporary Alpha results to one record per reached fact in a stage.
- Keep the order of evaluation, short circuits, diagnostics, visits and host
  calls intact. Keep resource instrumentation outside the library.

## Impact

The change is local to mixed predicates. No changes to the rule format, public
API, configured limits, lookup eligibility, policy or Flow.
