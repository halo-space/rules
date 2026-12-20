# Design

The existing `minimum` job already derives the highest `rust-version` from
both package manifests and installs that toolchain. After the consumer checks,
run `cargo test --workspace --all-targets --all-features` in the same job. This
covers both crates, integration tests, examples, and benches using the exact
minimum toolchain selected by the job.

The stable `build` job remains unchanged so that each job has one responsibility
and failures identify whether compatibility or current-toolchain quality
regressed.
