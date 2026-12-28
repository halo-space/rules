# Report rule coverage

## Why

Assertions and version comparisons can agree without exercising a rule. A
missing input type, rejected conditions and a policy that always selects a
different rule require different follow-up work.

## What changes

- Add a source-only `halo-cases coverage RULES CASES` command.
- Classify each declaration using existing plan inspection and one explanation
  per sample. Keep rule, case, binding and pattern counts separate.
- Report failed inputs and interrupted stages apart from successful coverage.
  Keep aggregation, diagnostics and acceptance thresholds in the host.
