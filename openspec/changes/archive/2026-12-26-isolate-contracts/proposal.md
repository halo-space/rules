# Isolate candidate builds and consolidate external checks

## Why

Verifying an archive with the workspace build directories can replace direct-link
libraries with a same-version build from extracted sources. Duplicate consumer
manifests and overlapping jobs can disagree on what each release check covers.

## What Changes

- Provide one entry point for path, candidate and exact registry contracts.
- Run packaging and independent consumers in separate fresh Cargo directories.
- Share consumer tests, version selection and reporting. Keep the published
  README check and the minimum Rust job independently reproducible.
- Fail closed on stale archives, missing versions and failed checks.

## Impact

CI, release documentation and host scripts change. Crate APIs are unaffected.
