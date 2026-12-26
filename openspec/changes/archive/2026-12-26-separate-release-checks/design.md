# Release boundaries

## Candidates

Use the manifests as the version pair. The candidate check reads both
READMEs from unpacked, verified archives. Each source example keeps its
documented paths. Each crates.io example keeps the exact dependency
requirement and code, with an archive patch only in its temporary client.
Check the actual resolved paths and versions, including the rules dependency
of Flow. A missing snippet, stale pin or broken example fails the candidate.

## After upload

Only the published-release and manual events enable the registry job.
Keep the README check and full consumer check separately visible. The former
uses the documented dependency blocks without patches. The latter pins both
manifest versions and owns the registry contract report. Require crates.io
sources, checksums and matching versions in both. Missing or partial uploads
must fail without waiting, silently skipping, or using local packages.

## Verification

Use a disposable two-package workspace and an empty offline Cargo home to
prove the candidate can run without either published version. Check failure
with the same versions in registry mode and rejection of stale pins and
broken examples. Run a separate real-workspace rehearsal in a temporary
copy. Do not publish any package during validation.
