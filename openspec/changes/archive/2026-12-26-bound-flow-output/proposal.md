# Bound Flow output bytes

## Why

Each terminal branch currently copies a node name before checking capacity.
A graph with one 64 KiB node and 128 unhandled messages retains 8 MiB of
names even though its messages occupy only 3,840 bytes. No existing ceiling
covers the encoded result.

## What Changes

- Add `limits::Run::max_output_bytes` to Flow, defaulting to 32 MiB per run.
- Admit completed records using borrowed labels and measured message bytes.
- Bound the complete compact JSON output including the flow ID and final stats.
- Preserve message, staging, queue, join and observer semantics. Provide the
  new setting in exhaustive Rust struct literals. The JSON format stays fixed.
