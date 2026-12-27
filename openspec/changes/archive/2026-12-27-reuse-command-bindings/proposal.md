# Reuse command bindings

## Why

The executor resolves and orders binding identities for a selected hit,
then repeats the work in each invoke. On the baseline host, building one
128-binding view took about 4.76 microseconds, and a hit with 64 invokes
built it 65 times. Assignments change fact data, leaving type and ID stable.

## What changes

- Reuse the admitted matched record for all commands of that hit.
- Read arguments from current facts, with variable state local to the action.
- Measure binding preparation separately from full execution and compare
  no-command, single-command and repeated-command cases.
- Preserve record order, budgets, error priority, public types and ownership.
