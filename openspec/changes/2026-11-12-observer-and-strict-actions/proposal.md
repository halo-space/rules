# Change: Add execution observers and strict action targets

## Why

Execution statistics are useful after a decision, but hosts also need live
phase callbacks for metrics and tracing. Action assignment currently creates
missing intermediate objects, which can turn a misspelled path into silent
schema drift.

## What changes

- Add an optional execution observer API for start, selected hits, actions,
  failures, and completion.
- Make `assign` require every intermediate object in its target path to
  already exist. Direct leaf assignment remains allowed.
- Preserve deterministic matching and action ordering.

## Scope

This change affects the `rules` crate only. It does not add external side
effects, retries, or concurrent flow scheduling.
