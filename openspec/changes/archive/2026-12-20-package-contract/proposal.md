# Change: Close the package archive verification loop

## Why

`cargo package --workspace` can verify `halo-flows` against an already
published `halo-rules` version instead of the candidate archive in the same
checkout. That makes a local API change look broken or allows a stale dependency
to hide until release.

## What changes

- Add one package contract command that verifies the rules package, creates the
  Flow archive without the stale registry verification step, and runs the
  packaged quick starts against both local archives.
- Use the same command in CI and document it as the release preflight.
- Keep package verification outside the runtime crates.

## Non-goals

- No dependency on a private registry or network service.
- No change to package names or release versions.
- No runtime API compatibility layer.
