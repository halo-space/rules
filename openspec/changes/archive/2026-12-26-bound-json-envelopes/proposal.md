# Bound JSON envelopes at the sending boundary

## Why

A value admitted at depth 127 can fail to decode after an outer object or
array is added. The host needs to check the actual record it will transmit
without changing what a local rule or component can process.

## What Changes

- Add a borrowed, bounded compact JSON encoder for hosts. Count containers
  in the complete transmitted shape, including any surrounding host record.
- Keep admission, execution budgets, ordinary Serde and disposal unchanged.
- Compare typed round trips across rule and Flow records and show how to
  withhold an excessive envelope before any transport write.
