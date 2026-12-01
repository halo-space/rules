# Change: Add structured flow execution error context

## Why

Flow errors currently prefix a node name into a message, but callers cannot
inspect the failing node or execution step without parsing text.

## What changes

- Add optional node and step fields to `flows::Error`.
- Attach node and step context to component, route-contract, dispatch, and
  runtime-limit errors raised during a run.
- Keep error codes and deterministic FIFO scheduling unchanged.
