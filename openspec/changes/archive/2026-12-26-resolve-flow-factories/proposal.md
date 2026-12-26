# Resolve Flow factories before construction

## Why

A graph that refers to an unregistered component can invoke earlier host
factories before compilation fails. Those calls can allocate resources or
prepare rules for a plan that can never be built.

## What Changes

- Validate the graph, then resolve component kinds in node declaration order.
- Build components only after every lookup succeeds.
- Keep configuration and declared route checks local to each constructed node.

## Impact

An unknown kind takes precedence over earlier factory or route errors.
Graph errors still take precedence over missing registrations. Public Rust
signatures, definition fields and error codes remain unchanged.
