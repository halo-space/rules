# Design

`ci/package_contract.py` runs three bounded steps in order:

1. `cargo package -p halo-rules` verifies the rules archive and its source
   manifest.
2. `cargo package -p halo-flows --no-verify` creates the Flow archive without
   resolving its path dependency through the registry.
3. `ci/quickstart.py archives` unpacks both candidate archives, patches the
   Flow consumer to the local rules archive, and compiles and runs the README
   source examples outside the workspace.

The first step still performs Cargo's normal archive verification. The third
step verifies the dependency closure against the exact candidate artifacts and
therefore catches missing packaged files, stale README snippets and public API
drift. CI and release documentation call this command instead of the workspace
verification that can select a stale published dependency.
