# Tasks: Stable Fact Handles and Scan Oracle M9.4.1

- [x] Add and strictly validate this implementation OpenSpec.
- [x] Add the internal FactHandle and Memory handle resolution.
- [x] Convert bindings, candidate indexes, lookup buckets, and executor scope
  resolution to handles without a parallel raw-index representation.
- [x] Add crate-internal canonical MatchSnapshot and ScanOracle test support.
- [x] Add handle, ordering, output, and strict-error regression tests.
- [x] Replay deterministic insert/update/retract fixture operations through the
  scan oracle.
- [x] Run full Rust, Rustdoc, Clippy, and OpenSpec validation.
- [x] Keep the production matcher unchanged as the scan implementation; do not
  add a persistent runtime or compatibility backend.
