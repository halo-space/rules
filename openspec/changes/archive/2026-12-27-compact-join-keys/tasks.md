## 1. Implementation

- [x] 1.1 Record the baseline for duplicate, shared and distinct columns.
- [x] 1.2 Deduplicate lookup descriptors without changing predicate evaluation.
- [x] 1.3 Keep compact composite buckets and verify exact equality on hash matches.

## 2. Verification

- [x] 2.1 Cover collisions, precision, fallback, ordered failures and visits.
- [x] 2.2 Compare semantics and allocation peaks and update issue and documentation.
- [x] 2.3 Verify the workspace, external contracts, formatting and OpenSpec.
