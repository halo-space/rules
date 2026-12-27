# Preflight Flow exit declarations

## Why

A blank, repeated or connected unhandled label currently fails after one or
more host factories have run. The graph already contains everything needed
to detect these mistakes before construction.

## What changes

- Check all explicit exits after graph and join validation and before resolving
  component kinds, in both routing modes.
- Keep component-specific route checks after construction, preserving the
  first failing node, source location and declared target order.
- Verify error snapshots, factory call counts and multi-error precedence.

## Impact

A structural exit error can now precede a missing registration or an earlier
configuration error. Valid graphs keep their behavior. No new configuration,
runtime state or public entry point is needed.
