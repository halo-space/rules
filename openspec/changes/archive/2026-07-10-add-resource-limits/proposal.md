# Change: Add Compilation and Execution Resource Limits

## Why

Rule JSON and facts may come from callers that are not fully trusted. The
expression compiler currently accepts unbounded source, token, nesting, and AST
complexity, while the matcher eagerly materializes partial bindings and hits
without a bound. Deep expressions can exhaust the process stack, and broad
multi-pattern rules can grow as a Cartesian product before hit policy reduces
the result.

The engine needs deterministic resource boundaries before matcher indexes or
the accepted rule surface expand further.

## What Changes

- Add a public `Limits` value with safe compilation and execution defaults.
- Keep `Engine::from_json(...).execute(...)` using those defaults.
- Add explicit construction and one-shot entry points for caller-provided
  limits, including Plan Cache construction.
- Bound expression source bytes, token count, parser nesting, and AST depth and
  node count before a Plan is produced.
- Bound partial bindings and total hits while matching.
- Include compilation limits in Plan Cache identity so cache reuse cannot
  bypass a stricter compilation request.
- Return `ResourceLimitExceeded` with the violated limit instead of truncating
  matches or silently changing rule semantics.

## Impact

- Affected code: public engine API, compiler, expression lexer/parser, cache,
  runtime matcher, and errors.
- Affected docs: runtime architecture and public API examples.
- Canonical JSON Rule IR and default `Engine::from_json(...).execute(...)`
  usage remain unchanged.
- Limits are process-safety controls and are not stored in Rule IR or Plan.
