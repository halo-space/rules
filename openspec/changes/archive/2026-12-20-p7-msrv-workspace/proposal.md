# Change: Run the full workspace on the minimum Rust version

## Why

The minimum-version CI job currently compiles and tests the independent
consumer only. A regression in an internal test, example, benchmark, or one of
the two library targets can therefore pass CI while failing on the declared
Rust 1.97.0 minimum.

## What changes

- Run the complete workspace test matrix with all features on the minimum Rust
  toolchain.
- Keep the independent consumer checks because they verify the published API
  boundary separately.
- Leave the stable job responsible for formatting, Clippy, documentation,
  packaging, and examples.

## Scope

This change only strengthens CI coverage. It does not change runtime behavior,
public APIs, or the declared minimum Rust version.
