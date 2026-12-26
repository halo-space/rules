# Project context

The workspace contains two Rust libraries. `halo-rules` evaluates JSON rule
definitions synchronously. `halo-flows` orchestrates host components and can
use a rule engine through the decision adapter. The dependency points from
Flow to rules.

## Current references

- [Documentation index](../docs/README.md) distinguishes source usage, published examples and historical records.
- [Capability matrix](../docs/capabilities.md) defines the boundary between each crate and its host.
- [Runtime architecture](../docs/runtime-architecture.md) maps compiler, matching and scheduling responsibilities to source modules.
- [Rust guidelines](../docs/rust-guidelines.md) govern implementation. The package manifests declare the minimum Rust version, and [rust-toolchain.toml](../rust-toolchain.toml) selects the development channel.
- [Release checks](../docs/release.md#独立工程验证) cover local, packaged and published consumers.
- [Active issues](../docs/issues.md) track outstanding work and acceptance evidence.

## Change process

Start architecture or behavior changes with an OpenSpec proposal and validate
it strictly before implementation. Update the owning reference when a contract
changes. [Current specifications](specs) describe accepted requirements.
[Archived changes](changes/archive) preserve the reasoning at the time of each
decision. Historical examples may target earlier interfaces.
