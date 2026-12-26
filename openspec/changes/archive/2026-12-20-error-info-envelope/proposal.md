# Change: Add serializable error snapshots

## Why

Rules and Flow expose structured error accessors, but a host crossing a process
boundary has to rebuild an envelope manually. `Display` text is not a stable
machine-readable protocol.

## What changes

- Add `error::Info` to both crates and `Error::info()` as the conversion point.
- Preserve rules location and identity fields, and Flow node, step, join and
  nested rules source fields.
- Use camel-case field names and snake-case code values for Serde transport.
- Keep the snapshot diagnostic-only. Retry, persistence and idempotency remain
  host responsibilities.
