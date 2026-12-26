## Why

Engine exposes five ways to validate or construct a definition. Cached construction reaches into compiler internals, duplicating ownership of decoding, limits and plan creation.

## What Changes

- **BREAKING** Remove Engine::validate, build_with, build_cached and build_cached_with without aliases.
- Preserve Engine::build as the default shortcut. Compiler owns validate, compile and explicit compile_cached.
- Keep function-bound plans out of shared caches. Migrate workspace callers and check downstream source compatibility with the new surface.

## Impact

Rules Rust callers using removed methods must migrate. JSON, errors, Flow Plan construction and decision execution stay unchanged.
