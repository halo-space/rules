# Import decision tables

## Why

Hosts maintaining rows of similar order rules need a reviewable spreadsheet export and a way to locate rule errors in the source. Compiling to ordinary Rule JSON lets hosts keep their existing tests, deployment and execution paths.

## What Changes

- Add an independent, unpublished `halo-table` tool under `tools/table` for UTF-8 CSV. Accept a rule set ID and an explicit hit policy.
- Translate each data record into one rule, preserving the order of rows, patterns and actions. Validate the result through the public rule compiler.
- Provide a separate coordinate map and structured failures. Exercise the same inputs against imported and hand-authored rules.

## Impact

No library dependency, Rule IR, control-flow or runtime API changes. Spreadsheet editing, workbook conversion, host extensions, deployment and side effects stay with the host.
