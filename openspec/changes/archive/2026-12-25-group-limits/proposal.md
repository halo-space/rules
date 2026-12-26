## Why

Flat limits mix construction and runtime settings. The rules cache projects selected fields by hand. The runtime also reads parser depth when checking host results. Flow carries graph construction settings through every run.

## What Changes

- **BREAKING** Group each crate's Limits into compile and run. Keep existing entry methods, defaults and max_* names. Return only the effective run group from Engine::limits and Runner::limits.
- Use the complete rules compile group as the cache key component. Configure calls and arguments independently per phase and use runtime value depth for runtime results.
- Keep Flow graph checks, run ceilings, per-request Options and decision-node rule limits separate.

## Impact

Rust configuration literals and limits readers must migrate. No new JSON fields, aliases or operational settings in definitions.
