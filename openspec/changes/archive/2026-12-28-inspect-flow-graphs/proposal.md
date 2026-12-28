# Inspect Flow graphs before construction

## Why

Authors need to validate and display a graph before production factories, rule compilers or external dependencies are available. Building a runner can trigger initialization and exposes no portable view of the graph.

## What Changes

- Add `flows::inspect::graph` and `graph_with` for a serializable graph with optional registry checks.
- Share admission, definition, topology, registration and fixed route checks with construction.
- Separate unchecked kinds, registered factories awaiting construction and statically verified handlers. Keep execution and message checks on `Runner`.

## Impact

The existing JSON definition, component contracts, construction order and run behavior remain unchanged. Inspection adds no runtime state or required host callbacks.
