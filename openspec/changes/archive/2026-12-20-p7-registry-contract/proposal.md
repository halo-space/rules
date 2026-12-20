# Change: Verify the published API contract independently

## Why

The current consumer tests use path dependencies from the workspace. The README
registry check verifies only the two quick-start programs, so a package archive
or published API change can escape the broader public surface and wire-format
tests.

## What changes

- Add a standard-library Python harness that creates a temporary consumer
  project with exact crates.io versions from both package manifests.
- Copy the existing consumer integration tests into that project and run them
  with all feature combinations.
- Run the registry contract in CI after the README registry quick start.

## Scope

This change adds release verification only. It does not change library runtime
behavior or public types.
