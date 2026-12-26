# Bound rendered action data

## Why

An expression result can fit its own value limit while its enclosing template
pushes the resulting event payload or command arguments beyond 127 containers.
A consumer using the default JSON decoder then cannot read that field alone.

## What Changes

- Enforce the existing structural ceiling separately for each rendered payload and argument object.
- Identify the exact insertion that failed and preserve the rule cause through a Flow decision.
- Keep value limits, output byte accounting and outer transport framing independent.

## Impact

Deep combinations previously returned as successful decisions will fail with the
existing resource error. No configuration, public Rust type or wire field changes.
