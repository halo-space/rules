## 1. Specification

- [x] 1.1 Strictly validate the M9.4.10 proposal, design, and delta specs.

## 2. Business Result

- [x] 2.1 Replace the public Output type with Decision and move its model to result.rs.
- [x] 2.2 Update Engine execution and one-shot evaluation return types.
- [x] 2.3 Migrate rule examples, tests, docs, and the flow decision adapter.
- [x] 2.4 Preserve the serialized decision shape without a compatibility alias.

## 3. Incremental Internals

- [x] 3.1 Move runtime/network to runtime/incremental.
- [x] 3.2 Replace Network and topology terminology with local Index/path names.
- [x] 3.3 Rename hidden benchmark Topology to Lifecycle and scenario IDs to incremental.
- [x] 3.4 Rename incremental state Limits fields and diagnostics without changing values.

## 4. Verification

- [x] 4.1 Run formatting, all-target/all-feature Clippy, workspace tests, and rustdoc.
- [x] 4.2 Run lifecycle benchmark smoke/quick verification.
- [x] 4.3 Run strict validation for all OpenSpec changes and specs.
- [x] 4.4 Run `git diff --check` and review responsibilities and context-aware naming.
