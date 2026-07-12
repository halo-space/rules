## 1. Specification

- [x] 1.1 Strictly validate the M9.4.8 proposal, design, and delta specs.

## 2. Ownership and Transactions

- [x] 2.1 Add affected-path lookup to immutable topology.
- [x] 2.2 Add exact insert, update, and retract undo values to Memory.
- [x] 2.3 Move affected derived records into rollback checkpoints without cloning State.
- [x] 2.4 Split mutation and propagation out of `state.rs`.

## 3. Localized Recalculation

- [x] 3.1 Add validated bulk State loading and build each path once.
- [x] 3.2 Rebuild only paths referencing a changed Fact type.
- [x] 3.3 Preserve unaffected evaluations, frontiers, Alpha results, and dependencies.
- [x] 3.4 Remove global `rebuild()` and whole-State lifecycle clones.

## 4. Resource Boundaries

- [x] 4.1 Add operation-local propagation candidate-visit accounting.
- [x] 4.2 Preserve aggregate live-state accounting while path records are replaced.
- [x] 4.3 Verify every limit failure restores exact Memory, revision, identity, and derived state.

## 5. Correctness Coverage

- [x] 5.1 Add bulk-load parity and validation tests.
- [x] 5.2 Add unrelated-path preservation and unrelated-Fact lifecycle tests.
- [x] 5.3 Add quantified earlier-candidate update/retract differential tests.
- [x] 5.4 Keep randomized lifecycle, ordering, strict-error, and cardinality parity passing.

## 6. Measurement and Documentation

- [x] 6.1 Switch the hidden benchmark harness to bulk load.
- [x] 6.2 Add unrelated-Fact scaling scenarios and rerun lifecycle Criterion.
- [x] 6.3 Document M9.4.8 results and the resulting production decision.
- [x] 6.4 Update architecture and implementation roadmap without changing production matcher selection.

## 7. Verification

- [x] 7.1 Run workspace formatting, all-target/all-feature Clippy, tests, and rustdoc.
- [x] 7.2 Run strict validation for all OpenSpec changes and specs.
- [x] 7.3 Run `git diff --check` and review responsibilities and context-aware naming.
