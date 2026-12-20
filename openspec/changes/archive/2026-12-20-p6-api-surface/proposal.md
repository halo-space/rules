# Tighten the public API surface

## Why

The published crates expose result types both from the crate root and through public `stats` modules. This gives users two paths for the same type and makes the ownership boundary less clear.

## What Changes

- Keep `rules::Stats` and `flows::Stats` as the single public paths for statistics.
- Make the implementation `stats` modules private.
- Add a consumer check and update API documentation to distinguish root types from extension modules.
- Review every remaining public module and record why it remains public.
