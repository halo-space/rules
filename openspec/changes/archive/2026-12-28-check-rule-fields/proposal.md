# Check host-declared fields at compilation

## Why

A misspelling such as is_missing(o.hlod) can pass compilation and select
the wrong rule. The host knows its fact types. The engine cannot infer
which dynamic keys are valid from a sample or a dependency name alone.

## What changes

- Add optional typed fact data declarations to Compiler.
- Check paths and definite expression type conflicts on the existing parsed
  rule, with the rule id and original expression or template location.
- Leave unconfigured compilation, rule JSON and all execution paths intact.
- Document cache isolation, optional and open fields and the boundary with
  host data validation. Add a runnable example and external checks.
