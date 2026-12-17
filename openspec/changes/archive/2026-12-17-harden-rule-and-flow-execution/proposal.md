# Harden rule and Flow execution

## Why

A quoted Fact key can be reported as missing. Eager vars can turn a skipped
branch into an error. Invalid targets, inaccurate counts, lost error context,
late output checks and duplicate edges make failures difficult to predict.

## What Changes

Implement the P0 and P1 items in `docs/issues.md`. Use demand-driven variable
evaluation, compiled assignment paths, indexed diagnostics, per-pattern counts,
bounded serialization and pre-dispatch graph and capacity checks. Keep later
adoption and extension proposals in the issue list.
