# Require named facts

## Why

Serde derives can accept a positional sequence for Fact while the decision
node requires named records. The same invalid JSON can reach the engine on
one path and fail at the input boundary on the other.

## What Changes

- Require a named object for every Fact including collection and decision entries.
- Keep one record contract for Serde and the Flow adapter. Preserve native
  JSON decoding and move owned message fields without re-encoding business data.
- Keep structure errors separate from engine admission and document the
  removal of positional record decoding.
