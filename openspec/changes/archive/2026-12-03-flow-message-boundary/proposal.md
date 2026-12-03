# Bound Flow message resources

## Why

Flow limits currently bound the graph and scheduler, while a component can
grow a message payload or metadata without a per-message boundary. A bounded
in-memory runtime needs one limit for the value carried through the graph and
stored in completions.

## What Changes

The change adds `Limits.max_message_bytes`, checks the serialized `Message`
before it enters a run and before a component result is queued or recorded,
and returns the existing resource-limit error when the boundary is exceeded.

## Non-goals

The change does not add persistence, delivery, retries, truncation, or
field-specific payload and metadata limits.
