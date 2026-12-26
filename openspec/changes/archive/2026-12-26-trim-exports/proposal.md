## Why

Rust consumers can name the same type through both the crate root and a public module. Helpers compete with common entry points. Flow node accessors repeat the type name or forward to Vars and Output repeats a Stats field. The rule error code accessor differs from the other three and public builders allow hosts to fabricate engine-owned phases and rule identities.

## What Changes

- Give each public type one import path. Keep core inputs, controls, results and extension traits accessible.
- Move rule observer adapters to observer and the Flow component future to flow.
- Return copyable codes consistently. Reserve phase and rule attribution for the engine.
- Keep node identity, variables and counters with their respective owners.
- Migrate clients, examples and guides, then verify public and removed paths externally.

## Impact

Breaking Rust source changes without aliases. No changes to graph definitions, wire fields, limits, error payloads, callback ordering or execution semantics.
