## Decisions

- A single CLI selects the source. Use the checked-in consumer manifest and
  tests for every full contract. Verify dependencies against the selected
  source and version. Run each full-feature area once. The stable job also
  covers the three remaining JSON feature combinations.
- Scope Cargo target and intermediate build paths to the subprocess. Use
  separate fresh output trees for packaging and consumers, even with inherited
  Cargo settings. Inspect extracted sources, then patch Flow's dependency
  to the local rules candidate only in archive clients.
- Run documented registry examples in ordinary CI. Run the exact registry
  contract on publication or explicit dispatch, using the current manifests.
  Never infer that an unavailable version or network error is a pass.
- Select minimum Rust from both manifests and run the same local contract in
  an independent job. Only successful runs may leave a passing report.

## Verification

Exercise same-version packaging with inherited paths, verify workspace library
identity and dependency files before and after, and cover divergent sources,
failed reports, JSON combinations and minimum-version selection.
