# Bound retained case reports

## Why

Assertion failures and version changes repeat case names, rule IDs and paths in memory until the final report is written. The detail count per channel does not protect large suites. With one 64 KiB rule ID and 480 one-change inputs each command retains about 30 MiB of serialized rows.

## What Changes

- Encode assertion and comparison rows as they are produced. Share one bounded host-side buffer and keep the established output order.
- Spill beyond 1 MiB to an automatically removed temporary file and bound the compact cases array at 32 MiB.
- On overflow keep grading all inputs exactly once. Refuse incomplete output with a bounded diagnostic, final counts and tool-error status.

## Impact

- Affected specs: validation
- Affected code: tools/cases, CLI tests and documentation
- Unchanged: rule execution, library dependencies, coverage, table import and fixture admission
