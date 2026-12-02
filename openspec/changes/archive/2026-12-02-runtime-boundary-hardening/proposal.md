# Runtime boundary hardening

## Why

Define the next optimization phase for the reusable `halo-rules` and `flows`
crates. Keep the framework focused on deterministic rule evaluation and
in-memory flow orchestration while making the boundaries needed by business
systems explicit.

## What Changes

The change covers public contract cleanup, single-responsibility module
layout, transport-friendly values, observability, release quality, and
scenario documentation. It deliberately does not add persistence or business
infrastructure implementations.

## Non-goals

Business systems remain responsible for rule storage, facts, documents,
objects, vectors, embedding services, message delivery, workflow checkpoints,
and idempotency records. The framework only owns one in-memory execution and
returns deterministic results or typed errors.
