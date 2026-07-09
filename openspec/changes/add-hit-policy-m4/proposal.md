# Change: Add Hit Policy M4

## Why

Matcher can now find satisfied rules, but the runtime still needs a conflict
resolution step before action execution. M4 keeps the code naming lightweight:
matcher returns hits, then policy sorts those hits and applies hit policy.

## What Changes

- Add runtime hit records.
- Make matcher return hits instead of matched output directly.
- Add policy sorting by salience, sequence, and binding sequence.
- Add hit policy support for `all`, `first`, `priority`, and `unique`.
- Convert selected hits into `Output.matched`.

## Impact

- Aligns with the conflict-resolution part of classic rules engines such as
  Drools, without naming the first implementation as a full Agenda.
- Keeps matcher focused on pattern matching.
- Keeps future action execution behind policy selection.
