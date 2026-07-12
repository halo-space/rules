## 1. Specification

- [x] 1.1 Strictly validate the M9.4.9 proposal, design, and delta specs.

## 2. Path Ownership

- [x] 2.1 Give each Network path an independent derived-record container.
- [x] 2.2 Replace global predicate extraction with direct selected-path checkpoints.
- [x] 2.3 Maintain exact aggregate usage across take, rebuild, discard, and restore.
- [x] 2.4 Keep propagation and snapshot access path-local without adding Join lookup.

## 3. Transaction and Accounting Safety

- [x] 3.1 Make dependency link accounting overflow-safe at its ownership boundary.
- [x] 3.2 Check revision advancement before moving the prior Fact.
- [x] 3.3 Return a typed failure for revision overflow and preserve exact State.
- [x] 3.4 Rename the mutation finalizer to express rebuild-or-rollback behavior.

## 4. Coverage and Measurement

- [x] 4.1 Add unrelated paths with populated derived records to preservation tests.
- [x] 4.2 Add quantified earlier-candidate retract differential coverage.
- [x] 4.3 Add dependency-count and revision-overflow focused tests.
- [x] 4.4 Add Criterion scaling with actual unrelated rule paths and Facts.
- [x] 4.5 Measure update and retract checkpoint cost without snapshot materialization.

## 5. Verification

- [x] 5.1 Run formatting, all-target/all-feature Clippy, workspace tests, and rustdoc.
- [x] 5.2 Run strict validation for all OpenSpec changes and specs.
- [x] 5.3 Run `git diff --check` and review file responsibility and context-aware naming.
