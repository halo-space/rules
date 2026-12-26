# Design

`ci/contract_report.py` creates a temporary consumer with exact local path
dependencies or exact registry versions. It runs the `surface`, `json` and
`api` integration targets independently so the report can classify public API,
JSON and error-envelope coverage. The API target includes the cross-crate error
snapshot assertion.

The report has a versioned `halo-space.contract.v1` envelope. It records the
source, package versions, the highest declared `rust-version`, each manifest's
declared version and one result per contract area. A result includes the Cargo
target, test count and status. The script fails on any test or version
resolution error and prints the report only after all areas pass.

The minimum Rust entry is a declared compatibility contract. CI continues to
run the same consumer under the minimum toolchain in its dedicated job. The
report does not pretend that the host tool can install or select a toolchain.
