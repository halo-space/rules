# Bound retained rule variables

## Why

The per-value limit and declaration count allow many independent values to stay
live in one lazy scope. In the release baseline, 48 root projections of one
1 MiB field retained about 96 MiB of additional heap. Borrowed reads of the
same field retained only a few KiB.

## What Changes

- **BREAKING** Add `rules::limits::Run.max_vars_bytes`, default 32 MiB, for
  compact bytes of owned variable results within one candidate or action.
- Reject an excessive store before copying a local projection, preserve the
  source variable path and leave borrowed values and aliases uncharged.
- Document the migration for complete Run literals and affected workloads.

## Impact

This changes runtime admission of lazy results. Rule definitions, compiled
plans, cache keys, Flow input limits and serialized data are unchanged.
