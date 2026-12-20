# P6 consumer examples and public API review

## Why

The published crates have technical coverage, but users still need complete business-shaped examples that show how rules and Flow fit into a host system. The public export surface also needs a deliberate review after the 0.4.0 and 0.2.0 releases.

## What Changes

- Add three runnable business examples for order risk and discounting, document processing and routing, and tenant event handling.
- Keep persistence, external I/O, embedding, object storage and message delivery in the host application.
- Review public exports and remove accidental implementation exposure while keeping the documented entry points stable.
- Document the three-part version policy and apply it to release guidance.
