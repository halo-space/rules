# Separate candidate and published checks

## Why

A version bump updates the two quick starts before crates.io can serve
both uploads. Running the registry clients on every push makes a valid
candidate depend on publication. Skipping the examples would leave the
published instructions untested until after upload.

## What Changes

- On pushes and pull requests run local, minimum and archive checks without
  requiring either candidate version on crates.io.
- Check both README dependency pins and execute both forms of each quick
  start against the isolated archives before upload.
- Require unpatched registry examples and the exact external contract on
  a published GitHub release or a manual post-upload workflow run.

## Impact

The CLI keeps separate `package`, `published` and `registry` commands.
No crate version, runtime API, publication action or report format changes.
