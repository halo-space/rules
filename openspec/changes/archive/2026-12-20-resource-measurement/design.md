# Design

`ci/resource-bench` is a separate binary with a local `GlobalAlloc` wrapper.
Warmup runs complete before counters reset. The rule case builds an Engine once
and measures repeated execution with deterministic Facts. The Flow case builds
a Runner once and measures bounded batches with deterministic cooperative
polling work. It reports elapsed percentile samples and allocator deltas.

`ci/resource_measure.py` launches the binary as a child process and adds
platform RSS from Python's `resource.getrusage`. macOS and Linux RSS units are
normalized to bytes. The script prints the binary JSON plus host RSS and keeps
all monitoring outside the libraries.

Results are diagnostic snapshots. They are reproducible only with a fixed
Rust toolchain, build profile, machine architecture and low background load.
The project does not fail builds on absolute performance values.
