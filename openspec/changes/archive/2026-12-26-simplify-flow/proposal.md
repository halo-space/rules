## Why

A configured component often needs an empty factory type. A public Plan only exposes the graph id before the caller moves it into Runner. Each combination of variables and run controls has a different method.

## What Changes

- Accept component constructor functions through the existing factory registration path.
- Build a ready Runner from the graph and registry, keeping Plan internal.
- Normalize one message or one variable/message pair per run or requested item. Keep controls separate.
- Migrate source clients and validate published and local quick starts independently.

## Impact

Breaking source change for Flow clients. No compatibility shims. Graph JSON, limits, message and variable serialization, rule APIs, ordering, errors and observation semantics stay unchanged.
