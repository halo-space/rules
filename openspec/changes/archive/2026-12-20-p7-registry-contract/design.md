# Design

`ci/registry_contract.py` reads the exact package versions from the two Cargo
manifests, writes a temporary independent Cargo project with registry-only
`halo-rules` and `halo-flows` dependencies, and copies `ci/consumer/tests` into
it. The test project keeps the existing `ordered` and `precision` features and
runs `cargo test --all-features`.

The temporary project is outside the workspace and has no path dependencies.
The existing path-based consumer job remains because it validates local package
integration, while this job validates what a published consumer actually
resolves.
